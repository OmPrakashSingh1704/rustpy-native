//! Generators and coroutines.
//!
//! A call of such a function only makes an object, which has places for the
//! variables of the function. The body becomes a function of its own that takes
//! this object. Each call of it goes on where the last one stopped, up to the
//! next `yield`. [`suspend`] turns the body into such a function.
//!
//! To close a generator, the runtime raises an exception at the `yield` where it
//! stopped. In this way, everything is released and every `finally` runs as
//! after any other error.

use super::*;
use crate::semantic::typed::{AsyncOp, Fold};

/// The attributes of the object, by position. Must match `PyGenerator` in the
/// runtime.
pub(super) const STATE: usize = 0;
const VALUE: usize = 1;
const HAS_VALUE: usize = 2;
/// Where the places for variables start.
pub(super) const PLACES: usize = 11;

/// The state after the end of the body.
const FINISHED: i64 = -1;

/// Stands for the parameter with the generator while its body is compiled.
pub(super) const GENERATOR: LocalId = LocalId(u32::MAX);

/// Divides every generator function into one that makes the object and one for
/// the body, which comes after all others.
pub(super) fn split(program: &typed::Program, functions: &mut Vec<Function>, globals: &[Ty], strings: &mut Vec<Constant>) {
    for (i, source) in program.functions.iter().enumerate() {
        if source.kind == FunctionKind::Plain {
            continue;
        }
        let body = FuncId(functions.len() as u32);
        let empty = Function {
            name: source.name.clone(),
            params: source.params,
            locals: functions[i].locals[..source.params].to_vec(),
            ret: Ty::Ptr,
            registers: 0,
            blocks: Vec::new(),
            unwind: None,
            is_leaf: true,
        };
        let whole = std::mem::replace(&mut functions[i], empty);
        let ret = |function: FuncId| machine_type(program.functions[function.0 as usize].ret);
        let (resumed, places) = suspend::split(whole, globals, &ret);
        functions.push(resumed);

        let maker = &mut functions[i];
        let mut out = Vec::new();
        let mut reg = || {
            maker.registers += 1;
            Reg(maker.registers - 1)
        };
        let description = Constant::Text(source.description.clone());
        let text = strings.iter().position(|s| *s == description).unwrap_or_else(|| {
            strings.push(description);
            strings.len() - 1
        });
        let args: Vec<Reg> = (0..7).map(|_| reg()).collect();
        let item = if let Type::Iterator(steps) = source.ret { steps.item } else { Type::None };
        out.push(Instruction::FunctionAddress { dst: args[0], function: body });
        out.push(Instruction::ConstStr { dst: args[1], value: StringId(text as u32) });
        for (dst, value) in
            [(args[2], places as i64), (args[3], kind(item)), (args[4], kind(source.sent())), (args[5], kind(source.result()))]
        {
            out.push(Instruction::ConstInt { dst, value });
        }
        out.push(Instruction::ConstBool { dst: args[6], value: source.kind == FunctionKind::Async });
        let object = reg();
        out.push(Instruction::CallRuntime { dst: Some(object), function: &rt::GENERATOR_NEW, args });
        for i in 0..source.params {
            let (value, address) = (reg(), reg());
            out.push(Instruction::LoadLocal { dst: value, local: LocalId(i as u32) });
            out.push(Instruction::TupleItem { dst: address, tuple: object, index: PLACES + i });
            out.push(Instruction::StoreItem { address, src: value });
        }
        maker.blocks.push(Block { instructions: out, terminator: Terminator::Return(object) });
    }
}

impl<'a> Lowering<'a> {
    // ---- The end of a function ----

    /// Returns a value from the function. All else is released.
    pub(super) fn finish_function(&mut self, value: Reg) {
        if self.source.kind == FunctionKind::Plain {
            return self.terminate(Terminator::Return(value));
        }
        self.give_value(value);
        let object = self.load(GENERATOR);
        let state = self.int(FINISHED);
        self.store_part(object, STATE, state);
        let more = self.bool(false);
        self.terminate(Terminator::Return(more));
    }

    /// Returns with the pending exception.
    pub(super) fn fail_function(&mut self) {
        let result = if self.source.kind == FunctionKind::Plain {
            self.zero(machine_type(self.source.ret))
        } else {
            let object = self.load(GENERATOR);
            self.runtime_void(&rt::GENERATOR_FAILED, vec![object]);
            self.bool(false)
        };
        self.terminate(Terminator::Return(result));
    }

    // ---- Values of generators ----

    /// The type of what this generator yields.
    fn yielded(&self) -> Type {
        if let Type::Iterator(steps) = self.source.ret { steps.item } else { Type::None }
    }

    fn store_part(&mut self, object: Reg, index: usize, src: Reg) {
        let address = self.define(|dst| Instruction::TupleItem { dst, tuple: object, index });
        self.emit(Instruction::StoreItem { address, src });
    }

    /// Puts an owned value where the user of this generator finds it.
    fn give_value(&mut self, value: Reg) {
        let object = self.load(GENERATOR);
        let has = self.int(1);
        self.store_part(object, VALUE, value);
        self.store_part(object, HAS_VALUE, has);
    }

    /// Takes the latest value out of a generator that has one.
    pub(super) fn take_value(&mut self, object: Reg, ty: Type) -> Reg {
        let address = self.define(|dst| Instruction::TupleItem { dst, tuple: object, index: VALUE });
        let value = self.load_item(address, ty);
        let none = self.int(0);
        self.store_part(object, HAS_VALUE, none);
        value
    }

    /// Whether an iterator has another value, which it then keeps until it is
    /// taken.
    pub(super) fn advance(&mut self, object: Reg, must: bool, pos: Pos) -> Reg {
        let must = self.bool(must);
        self.runtime_line(&rt::GENERATOR_NEXT, vec![object, must], pos)
    }

    /// Yields an owned value, and gives what is sent back if `used` is set.
    fn yield_value(&mut self, value: Reg, used: bool, pos: Pos) -> Reg {
        self.give_value(value);
        let next = self.new_block();
        self.terminate(Terminator::Yield(next));
        self.current = next;
        self.check_raised();
        let sent = self.source.sent();
        if matches!(sent, Type::None | Type::Unknown) {
            return self.int(0);
        }
        let object = self.load(GENERATOR);
        if !used {
            self.runtime_void(&rt::GENERATOR_DROP_SENT, vec![object]);
            return self.zero(machine_type(sent));
        }
        let optional = self.bool(sent.can_be_none());
        let src = self.runtime_line(&rt::GENERATOR_SENT, vec![object, optional], pos);
        self.define(|dst| Instruction::FromItem { dst, src, ty: machine_type(sent) })
    }

    /// Runs a generator, coroutine or task to its end.
    fn delegate(&mut self, inner: &Expr, ty: Type, pos: Pos) -> Reg {
        let object = self.expr(inner);
        self.hold((object, inner.ty));
        let (header, suspended, done) = (self.new_block(), self.new_block(), self.new_block());
        self.enter(header);
        let outer = self.load(GENERATOR);
        let more = if let Type::Task(_) = inner.ty {
            self.runtime_line(&rt::TASK_AWAIT, vec![outer, object], pos)
        } else {
            let needed = self.bool(!matches!(ty, Type::None | Type::Unknown) && !(ty.can_be_none() && machine_type(ty) == Ty::Ptr));
            self.runtime_line(&rt::GENERATOR_DELEGATE, vec![outer, object, needed], pos)
        };
        self.branch(more, suspended, done);
        self.current = suspended;
        // Errors that are raised here are passed on in the next round.
        self.terminate(Terminator::Yield(header));
        self.current = done;
        let result = if let Type::Task(_) = inner.ty {
            let src = self.runtime_line(&rt::TASK_RESULT, vec![object], pos);
            self.define(|dst| Instruction::FromItem { dst, src, ty: machine_type(ty) })
        } else {
            self.take_value(object, ty)
        };
        self.hold((result, ty));
        self.unhold(object);
        self.release((object, inner.ty));
        self.unhold(result);
        result
    }

    /// Evaluates an expression that runs generators or tasks.
    pub(super) fn step(&mut self, expr: &Expr) -> Reg {
        let pos = expr.pos;
        match &expr.kind {
            ExprKind::Yield { value, used } => {
                let value = self.expr_as(value, self.yielded());
                self.yield_value(value, *used, pos)
            }
            ExprKind::YieldEach { clause, item } => {
                let mut body = |s: &mut Self| {
                    let value = s.expr_as(item, s.yielded());
                    s.yield_value(value, false, pos);
                };
                self.iterate(&clause.pattern, &clause.iterable, &mut body, &mut |_| {});
                self.int(0)
            }
            ExprKind::Delegate(inner) => self.delegate(inner, expr.ty, pos),
            ExprKind::Next { iterator, default: None } => {
                let object = self.operand(iterator);
                self.advance(object.value.0, true, pos);
                self.finish_step(object, expr.ty)
            }
            ExprKind::Next { iterator, default: Some(default) } => {
                let object = self.operand_before(iterator, &[default]);
                let other = self.expr(default);
                let other = (self.convert((other, default.ty), expr.ty), expr.ty);
                self.hold(other);
                let more = self.advance(object.value.0, false, pos);
                self.unhold(other.0);
                let (iterator, Type::Iterator(steps)) = object.value else { unreachable!("checked by the analyzer") };
                let taken = |s: &mut Self| {
                    s.release(other);
                    let value = s.take_value(iterator, steps.item);
                    s.convert((value, steps.item), expr.ty)
                };
                let result = self.choose(more, expr.ty, taken, |_| other.0);
                self.hold((result, expr.ty));
                self.done(object);
                self.unhold(result);
                result
            }
            ExprKind::Send { iterator, value } => {
                let object = self.operand_before(iterator, &[value]);
                let Type::Iterator(steps) = iterator.ty else { unreachable!("checked by the analyzer") };
                let src = self.expr_as(value, steps.sent);
                let item = self.define(|dst| Instruction::ToItem { dst, src });
                self.runtime_line(&rt::GENERATOR_SEND, vec![object.value.0, item], pos);
                self.finish_step(object, expr.ty)
            }
            ExprKind::Throw { iterator, exception } => {
                let object = self.operand_before(iterator, &[exception]);
                let exception = self.expr(exception);
                self.runtime_line(&rt::GENERATOR_THROW, vec![object.value.0, exception], pos);
                self.finish_step(object, expr.ty)
            }
            ExprKind::Close(iterator) => {
                let object = self.operand(iterator);
                self.runtime_line(&rt::GENERATOR_CLOSE, vec![object.value.0], pos);
                self.done(object);
                self.int(0)
            }
            ExprKind::Async { operation, arg } => {
                let arg = self.operand_unless(true, arg, &[]);
                let args = vec![arg.value.0];
                let result = match operation {
                    AsyncOp::Run | AsyncOp::Result => {
                        let function = if *operation == AsyncOp::Run { &rt::ASYNC_RUN } else { &rt::TASK_RESULT };
                        let src = self.runtime_line(function, args, pos);
                        self.define(|dst| Instruction::FromItem { dst, src, ty: machine_type(expr.ty) })
                    }
                    AsyncOp::CreateTask => self.runtime_line(&rt::ASYNC_START, args, pos),
                    AsyncOp::Gather => self.runtime_line(&rt::ASYNC_GATHER, args, pos),
                    AsyncOp::Sleep => self.runtime(&rt::ASYNC_SLEEP, args),
                    AsyncOp::Done => self.runtime(&rt::TASK_DONE, args),
                };
                self.hold((result, expr.ty));
                self.done(arg);
                self.unhold(result);
                result
            }
            _ => unreachable!("handled by `expr`"),
        }
    }

    /// Takes the value of an iterator that has just been advanced.
    fn finish_step(&mut self, object: Operand, ty: Type) -> Reg {
        let value = self.take_value(object.value.0, ty);
        self.hold((value, ty));
        self.done(object);
        self.unhold(value);
        value
    }

    // ---- Loops with one result ----

    pub(super) fn fold(&mut self, fold: Fold, element: &Expr, clauses: &[Clause]) -> Reg {
        clauses.iter().for_each(|clause| self.renew_cells(&clause.pattern));
        if fold == Fold::Sum {
            return self.sum(element, clauses);
        }
        let result = self.new_local(Ty::Bool);
        let start = self.bool(fold == Fold::All);
        self.store(result, start);
        let end = self.new_block();
        self.enter_loop(end, end);
        let target = self.loops.pop().expect("just added");
        self.clauses(clauses, &mut |s| {
            let value = s.expr(element);
            // The first item that decides it ends all loops.
            let (decided, next) = (s.new_block(), s.new_block());
            if fold == Fold::Any {
                s.branch(value, decided, next);
            } else {
                s.branch(value, next, decided);
            }
            s.current = decided;
            let answer = s.bool(fold == Fold::Any);
            s.store(result, answer);
            s.jump_out(target, target.end);
            s.current = next;
        });
        self.enter(end);
        self.load(result)
    }

    /// Adds up integers of any size.
    fn sum(&mut self, element: &Expr, clauses: &[Clause]) -> Reg {
        // An error in the loop must release the sum, so something has to own it.
        let zero = self.int(0);
        let zero = self.to_big((zero, Type::Int));
        let owner = (self.tuple(vec![(zero, Type::Big)]), Type::tuple(vec![Type::Big]));
        self.hold(owner);
        let end = self.new_block();
        self.enter_loop(end, end);
        self.loops.pop();
        let place = |s: &mut Self| s.define(|dst| Instruction::TupleItem { dst, tuple: owner.0, index: 0 });
        self.clauses(clauses, &mut |s| {
            let value = s.expr(element);
            let value = if element.ty == Type::Big { value } else { s.to_big((value, element.ty)) };
            let address = place(s);
            let old = s.define(|dst| Instruction::LoadItem { dst, address, ty: Ty::Ptr });
            let src = s.runtime(&rt::BIG_ADD, vec![old, value]);
            s.emit(Instruction::StoreItem { address, src });
            s.release((old, Type::Big));
            s.release((value, Type::Big));
        });
        self.enter(end);
        let address = place(self);
        let sum = self.define(|dst| Instruction::LoadItem { dst, address, ty: Ty::Ptr });
        self.retain((sum, Type::Big));
        self.unhold(owner.0);
        self.release(owner);
        sum
    }
}
