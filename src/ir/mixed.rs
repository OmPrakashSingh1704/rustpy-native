//! Values of several types.
//!
//! They are small objects that hold the kind of a value and the value. None is a
//! null pointer. The kind tells most types apart. Tuples with different lengths
//! have the same kind, and so have objects of all classes, and functions; for
//! those, the value itself has the answer.

use super::*;

impl<'a> Lowering<'a> {
    /// The value inside, of which `ty` must be the type. It is borrowed.
    fn unboxed(&mut self, mixed: Reg, ty: Type) -> Reg {
        let address = self.define(|dst| Instruction::TupleItem { dst, tuple: mixed, index: 0 });
        self.load_item(address, ty)
    }

    /// Whether a value has one of these types.
    pub(super) fn is_type(&mut self, value: Value, types: &[Type]) -> Reg {
        if let Type::Optional(_) = value.1 {
            return self.if_none(value, Type::Bool, |s| s.bool(false), |s, inside| s.is_type(inside, types));
        }
        let all = value.1.members();
        let wanted: Vec<Type> = all.iter().copied().filter(|ty| types.iter().any(|t| t.is_like(*ty))).collect();
        if wanted.is_empty() || wanted.len() == all.len() {
            return self.bool(!wanted.is_empty());
        }
        let tag = self.list_len(value.0);
        let mut tests = Vec::new();
        for ty in wanted {
            let clear = all.iter().filter(|other| kind(**other) == kind(ty)).count() == 1;
            tests.push((kind(ty), (!clear).then_some(ty)));
            if ty == Type::Big {
                tests.push((kind(Type::Int), None));
            }
        }
        if let [(kind, None)] = tests[..] {
            let rhs = self.int(kind);
            return self.define(|dst| Instruction::IntCompare { dst, op: CompareOp::Eq, lhs: tag, rhs });
        }
        let result = self.new_local(Ty::Bool);
        let (found, end) = (self.new_block(), self.new_block());
        for (kind, detail) in tests {
            let rhs = self.int(kind);
            let same = self.define(|dst| Instruction::IntCompare { dst, op: CompareOp::Eq, lhs: tag, rhs });
            let next = self.new_block();
            let Some(ty) = detail else {
                self.branch(same, found, next);
                self.current = next;
                continue;
            };
            let look = self.new_block();
            self.branch(same, look, next);
            self.current = look;
            let inside = self.unboxed(value.0, ty);
            // The length of a tuple, or the number of a class.
            let lhs = self.list_len(inside);
            match ty {
                Type::Tuple(items) => {
                    let rhs = self.int(items.len() as i64);
                    let same = self.define(|dst| Instruction::IntCompare { dst, op: CompareOp::Eq, lhs, rhs });
                    self.branch(same, found, next);
                }
                Type::Class(class) => {
                    let family = self.program.classes.iter().enumerate().filter(|(_, other)| other.info.is_a(class));
                    let family: Vec<usize> = family.map(|(id, _)| id).collect();
                    self.test_class(lhs, &family, found);
                    self.terminate(Terminator::Jump(next));
                }
                // Functions come after all classes.
                _ => {
                    let rhs = self.int(self.program.classes.len() as i64);
                    let same = self.define(|dst| Instruction::IntCompare { dst, op: CompareOp::Ge, lhs, rhs });
                    self.branch(same, found, next);
                }
            }
            self.current = next;
        }
        for (block, value) in [(self.current, false), (found, true)] {
            self.current = block;
            let value = self.bool(value);
            self.store(result, value);
            self.terminate(Terminator::Jump(end));
        }
        self.current = end;
        self.load(result)
    }

    /// The value inside a mixed one, which is borrowed. The result is owned.
    pub(super) fn unbox(&mut self, value: Value, to: Type) -> Reg {
        if let (Type::Optional(_), true) = (value.1, to.can_be_none()) {
            return self.if_none(value, to, |s| s.none(to), |s, inside| s.unbox(inside, to));
        }
        let value = self.inside(value);
        let inner = to.some();
        if inner == Type::Big {
            // It could have been put there as a machine number.
            let tag = self.list_len(value.0);
            let rhs = self.int(kind(Type::Int));
            let is_int = self.define(|dst| Instruction::IntCompare { dst, op: CompareOp::Eq, lhs: tag, rhs });
            let small = |s: &mut Self| {
                let number = s.unboxed(value.0, Type::Int);
                s.to_big((number, Type::Int))
            };
            return self.choose(is_int, Type::Big, small, |s| {
                let number = s.unboxed(value.0, Type::Big);
                s.retain((number, Type::Big));
                number
            });
        }
        let inside = self.unboxed(value.0, inner);
        self.retain((inside, inner));
        self.convert((inside, inner), to)
    }

    /// Makes a mixed value of an owned value that is not None.
    pub(super) fn mixed(&mut self, value: Value, to: Type) -> Reg {
        let whole = to.members().into_iter().find(|ty| ty.is_like(value.1));
        let value = match (value.1, whole) {
            (Type::Tuple(_) | Type::Row(_), Some(ty)) => (self.convert(value, ty), ty),
            _ => value,
        };
        let number = self.int(kind(value.1));
        let item = self.define(|dst| Instruction::ToItem { dst, src: value.0 });
        match self.renewed.filter(|_| matches!(value.1, Type::Int | Type::Big | Type::Float | Type::Bool)) {
            Some(var) => {
                let old = self.read(var);
                self.runtime(&rt::MIXED_RENEW, vec![old, number, item])
            }
            None => self.runtime(&rt::MIXED_NEW, vec![number, item]),
        }
    }

    /// Converts an owned mixed value to a type that includes it, where that
    /// means that a tuple in it has to look different.
    pub(super) fn remix(&mut self, value: Value, to: Type) -> Reg {
        let differs = |(from, to): &(Type, Type)| from.is_tuple() && from.is_like(*to) && from != to;
        let pairs = value.1.members().into_iter().flat_map(|from| to.members().into_iter().map(move |to| (from, to)));
        let mut result = value.0;
        for (from, wanted) in pairs.filter(differs) {
            let old = result;
            let found = self.is_type((old, value.1), &[from]);
            let changed = move |s: &mut Self| {
                let tuple = s.unbox((old, value.1.some()), from);
                s.release((old, value.1));
                s.mixed((tuple, from), wanted)
            };
            result = self.choose(found, to, changed, |_| old);
        }
        result
    }

    /// Gives a mixed value one of its types. Fails with the message if it has
    /// another one.
    pub(super) fn cast(&mut self, operand: Operand, to: Type, message: &Option<String>, pos: Pos) -> Operand {
        let value = operand.value;
        if let Some(message) = message {
            let fine = if let (Type::Optional(_), true) = (value.1, to.can_be_none()) {
                self.if_none(value, Type::Bool, |s| s.bool(true), |s, inside| s.is_type(inside, &to.members()))
            } else {
                self.is_type(value, &to.members())
            };
            let (wrong, next) = (self.new_block(), self.new_block());
            self.branch(fine, next, wrong);
            self.current = wrong;
            let (message, line) = (self.string(message), self.int(pos.line as i64));
            self.runtime_void(&rt::MIXED_FAIL, vec![message, value.0, line]);
            self.failed();
            self.current = next;
        }
        if to.is_mixed() {
            return Operand { value: (value.0, to), owned: operand.owned };
        }
        let owned = to.is_heap() && (operand.owned || to.some() == Type::Big);
        let result = if owned || matches!(value.1, Type::Optional(_)) && to.can_be_none() {
            self.unbox(value, to)
        } else {
            let inside = self.unboxed(value.0, to.some());
            self.convert((inside, to.some()), to)
        };
        let owned = owned || to.is_heap() && matches!(value.1, Type::Optional(_)) && to.can_be_none();
        self.done(operand);
        if owned {
            self.hold((result, to));
        }
        Operand { value: (result, to), owned }
    }

    /// Compares two values by what they are when the program runs.
    pub(super) fn compare_kinds(&mut self, left: Value, op: CompareOp, right: Value) -> Reg {
        let mut args = Vec::new();
        for (src, ty) in [left, right] {
            args.push(self.int(kind(ty)));
            args.push(self.define(|dst| Instruction::ToItem { dst, src }));
        }
        args.push(self.int(op as i64));
        args.push(self.int(self.line as i64));
        self.runtime(&rt::VALUES_COMPARE, args)
    }
}
