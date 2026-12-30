//! What happens when control leaves a block early: errors, `return`, `break`
//! and `continue`.
//!
//! After everything that can fail, compiled code looks for a pending exception
//! and goes to the innermost [`Frame`] if there is one. On the way it releases
//! what was in use: the values that are [held](Lowering::hold) by half-evaluated
//! expressions, and the objects that loops and handlers own. All of this only
//! exists in programs that can catch errors; in others, an error ends the
//! program at once.
//!
//! `return`, `break` and `continue` walk through the same [`Scope`]s, and also
//! run the `finally` blocks in them. Such a block is compiled once for every way
//! that leads through it.

use super::*;

/// Where errors go.
#[derive(Clone, Copy)]
pub(super) struct Frame {
    block: BlockId,
    /// The numbers of scopes and held values that stay valid there.
    scopes: usize,
    held: usize,
}

/// Something to do when control leaves a part of the program.
#[derive(Clone, Copy)]
pub(super) enum Scope<'a> {
    /// Release an object.
    Owned(LocalId, Type),
    /// Run a `finally` block. Errors in it go to the frame that was in use at
    /// the `try`, and `raise` in it refers to the exception from there.
    Finally { body: &'a [Stmt], frames: usize, handling: usize },
    /// The same for a call of `__exit__`.
    Exit { call: &'a Expr, frames: usize, handling: usize },
}

/// The targets of `continue` and `break`, and the state there.
#[derive(Clone, Copy)]
pub(super) struct Loop {
    pub next: BlockId,
    pub end: BlockId,
    pub scopes: usize,
    pub held: usize,
}

type Cleanup = (BlockId, Vec<Reg>, Vec<LocalId>);

/// The state that decides where errors go and what they release.
#[derive(Default)]
pub(super) struct Unwinding<'a> {
    pub scopes: Vec<Scope<'a>>,
    frames: Vec<Frame>,
    held: Vec<Value>,
    /// The exceptions that enclosing `except` blocks handle.
    handling: Vec<LocalId>,
    /// The blocks made so far, by what they release and where they go.
    cleanups: HashMap<Cleanup, BlockId>,
}

impl<'a> Lowering<'a> {
    // ---- Errors ----

    /// Makes errors release `value` until [`Self::unhold`]. Does nothing if they
    /// do so already, or if there is nothing to release.
    pub(super) fn hold(&mut self, value: Value) {
        let known = self.unwinding.held.iter().any(|(reg, _)| *reg == value.0);
        if self.program.catches && value.1.is_heap() && !known {
            self.unwinding.held.push(value);
        }
    }

    /// Must come before the value is released or gets another owner.
    pub(super) fn unhold(&mut self, reg: Reg) {
        self.unwinding.held.retain(|(held, _)| *held != reg);
    }

    /// Compiles one of several branches, which all start with the same values
    /// held.
    pub(super) fn branch_held<T>(&mut self, compile: impl FnOnce(&mut Self) -> T) -> T {
        let held = self.unwinding.held.clone();
        let result = compile(self);
        self.unwinding.held = held;
        result
    }

    /// The block for errors at this point.
    pub(super) fn error_target(&mut self) -> Option<BlockId> {
        let frame = *self.unwinding.frames.last()?;
        let held = self.unwinding.held[frame.held..].to_vec();
        let owned = self.unwinding.scopes[frame.scopes..].iter().map(|scope| match scope {
            Scope::Owned(local, ty) => (*local, *ty),
            // Each of these comes with a frame.
            Scope::Finally { .. } | Scope::Exit { .. } => unreachable!("handled by a frame"),
        });
        let owned = owned.collect();
        Some(self.cleanup(frame.block, held, owned))
    }

    /// A block that releases values and goes to `target`.
    fn cleanup(&mut self, target: BlockId, mut held: Vec<Value>, mut owned: Vec<(LocalId, Type)>) -> BlockId {
        let regs = held.iter().map(|(reg, _)| *reg).collect();
        let key = (target, regs, owned.iter().map(|(local, _)| *local).collect());
        if let Some(block) = self.unwinding.cleanups.get(&key) {
            return *block;
        }
        let (last_held, last_owned) = match held.pop() {
            None => match owned.pop() {
                None => return target,
                last => (None, last),
            },
            last => (last, None),
        };
        let next = self.cleanup(target, held, owned);
        let block = self.new_block();
        let current = std::mem::replace(&mut self.current, block);
        if let Some(value) = last_held {
            self.release(value);
        }
        if let Some((local, ty)) = last_owned {
            let value = self.load(local);
            self.release((value, ty));
        }
        self.terminate(Terminator::Jump(next));
        self.current = current;
        self.unwinding.cleanups.insert(key, block);
        block
    }

    /// Follows everything that can fail.
    pub(super) fn check_raised(&mut self) {
        if let Some(target) = self.error_target() {
            self.emit(Instruction::CheckRaised { target });
        }
    }

    /// Follows calls that always fail.
    pub(super) fn failed(&mut self) {
        let target = self.error_target();
        self.terminate(target.map_or(Terminator::Unreachable, Terminator::Jump));
    }

    /// Sends errors in what follows to `block`.
    pub(super) fn push_frame(&mut self, block: BlockId) {
        let (scopes, held) = (self.unwinding.scopes.len(), self.unwinding.held.len());
        self.unwinding.frames.push(Frame { block, scopes, held });
    }

    // ---- Leaving blocks ----

    pub(super) fn enter_loop(&mut self, next: BlockId, end: BlockId) {
        let (scopes, held) = (self.unwinding.scopes.len(), self.unwinding.held.len());
        self.loops.push(Loop { next, end, scopes, held });
    }

    /// Does what is necessary to get out of the scopes from number `scopes` on.
    /// It can happen that this never ends normally. What follows in the source
    /// is still inside them.
    fn leave(&mut self, scopes: usize) {
        let (saved_scopes, saved_frames) = (self.unwinding.scopes.clone(), self.unwinding.frames.clone());
        let saved_handling = self.unwinding.handling.clone();
        while self.unwinding.scopes.len() > scopes && !self.terminated() {
            match self.unwinding.scopes.pop().expect("there are more than `scopes`") {
                Scope::Owned(local, ty) => {
                    let value = self.load(local);
                    self.release((value, ty));
                }
                Scope::Finally { body, frames, handling } => {
                    self.unwinding.frames.truncate(frames);
                    self.unwinding.handling.truncate(handling);
                    self.block(body);
                }
                Scope::Exit { call, frames, handling } => {
                    self.unwinding.frames.truncate(frames);
                    self.unwinding.handling.truncate(handling);
                    self.expr(call);
                }
            }
        }
        self.unwinding.scopes = saved_scopes;
        self.unwinding.frames = saved_frames;
        self.unwinding.handling = saved_handling;
    }

    /// Leaves the function with an owned value.
    pub(super) fn return_value(&mut self, value: Value) {
        let ty = self.source.result();
        let value = (self.convert(value, ty), ty);
        self.branch_held(|s| {
            s.hold(value);
            s.leave(0);
            s.unhold(value.0);
            // In a `finally` block, this can replace another `return`.
            s.abandon(0);
        });
        if !self.terminated() {
            self.release_variables();
            self.finish_function(value.0);
        }
    }

    /// Releases the held values from number `from` on.
    fn abandon(&mut self, from: usize) {
        if !self.terminated() {
            for value in self.unwinding.held.split_off(from) {
                self.release(value);
            }
        }
    }

    /// Leaves a loop, or its current round.
    pub(super) fn jump_out(&mut self, to: Loop, target: BlockId) {
        self.branch_held(|s| {
            s.leave(to.scopes);
            s.abandon(to.held);
        });
        self.terminate(Terminator::Jump(target));
    }

    // ---- Statements ----

    pub(super) fn raise(&mut self, value: Option<&Expr>, pos: Pos) {
        let exception = match value {
            Some(value) => self.expr(value),
            None => {
                let handled = *self.unwinding.handling.last().expect("checked by the type analysis");
                let exception = self.load(handled);
                self.runtime_void(&rt::OBJECT_RETAIN, vec![exception]);
                exception
            }
        };
        self.raise_owned(exception, pos);
    }

    fn raise_owned(&mut self, exception: Reg, pos: Pos) {
        let line = self.int(pos.line as i64);
        self.runtime_void(&rt::RAISE, vec![exception, line]);
        self.failed();
    }

    /// Starts to handle the pending exception. A scope owns it from here on.
    fn take_raised(&mut self) -> LocalId {
        let exception = self.runtime(&rt::TAKE_RAISED, vec![]);
        let local = self.new_local(Ty::Ptr);
        self.store(local, exception);
        self.unwinding.scopes.push(Scope::Owned(local, self.exception_type()));
        local
    }

    fn exception_type(&self) -> Type {
        // All classes are released in the same way.
        Type::Class(self.program.classes[0].info)
    }

    /// Ends the handling of an exception and goes on at `end`.
    fn handled(&mut self, exception: LocalId, end: BlockId) {
        self.unwinding.scopes.pop();
        if !self.terminated() {
            let value = self.load(exception);
            self.release((value, self.exception_type()));
            self.terminate(Terminator::Jump(end));
        }
    }

    /// Raises the exception being handled again, and ends its scope.
    fn pass_on(&mut self, exception: LocalId) {
        self.unwinding.scopes.pop();
        if !self.terminated() {
            let value = self.load(exception);
            self.raise_owned(value, Pos::default());
        }
    }

    fn assign_exception(&mut self, var: VarRef, exception: LocalId) {
        let value = (self.load(exception), self.exception_type());
        self.retain(value);
        self.replace(var, value);
    }

    pub(super) fn try_statement(
        &mut self,
        body: &'a [Stmt],
        handlers: &'a [typed::Handler],
        else_body: &'a [Stmt],
        finally_body: &'a [Stmt],
    ) {
        if finally_body.is_empty() {
            return self.try_except(body, handlers, else_body);
        }
        let (failed, end) = (self.new_block(), self.new_block());
        let (frames, handling) = (self.unwinding.frames.len(), self.unwinding.handling.len());
        self.unwinding.scopes.push(Scope::Finally { body: finally_body, frames, handling });
        self.push_frame(failed);
        self.try_except(body, handlers, else_body);
        self.unwinding.frames.pop();
        self.unwinding.scopes.pop();
        self.block(finally_body);
        self.terminate(Terminator::Jump(end));

        self.current = failed;
        let exception = self.take_raised();
        self.block(finally_body);
        self.pass_on(exception);
        self.current = end;
    }

    fn try_except(&mut self, body: &'a [Stmt], handlers: &'a [typed::Handler], else_body: &'a [Stmt]) {
        if handlers.is_empty() {
            return self.block(body);
        }
        let (failed, end) = (self.new_block(), self.new_block());
        self.push_frame(failed);
        self.block(body);
        self.unwinding.frames.pop();
        self.block(else_body);
        self.terminate(Terminator::Jump(end));

        self.current = failed;
        let exception = self.take_raised();
        for handler in handlers {
            let next = self.new_block();
            if let Some(classes) = &handler.classes {
                let found = self.new_block();
                for class in classes {
                    let (value, class) = (self.load(exception), self.int(*class as i64));
                    let matches = self.runtime(&rt::EXCEPTION_MATCHES, vec![value, class]);
                    let other = self.new_block();
                    self.branch(matches, found, other);
                    self.current = other;
                }
                self.terminate(Terminator::Jump(next));
                self.current = found;
            }
            let scopes = self.unwinding.scopes.len();
            if let Some(var) = handler.var {
                self.assign_exception(var, exception);
            }
            self.unwinding.handling.push(exception);
            self.block(&handler.body);
            self.unwinding.handling.pop();
            let owner = self.unwinding.scopes[scopes - 1];
            self.handled(exception, end);
            self.unwinding.scopes.push(owner);
            self.current = next;
        }
        // After a handler for everything, nothing leads here.
        self.pass_on(exception);
        self.current = end;
    }

    /// Evaluates something, and goes to `stop` if that raises an exception of
    /// the class.
    pub(super) fn catch(&mut self, class: usize, stop: BlockId, evaluate: impl FnOnce(&mut Self) -> Reg) -> Reg {
        let failed = self.new_block();
        self.push_frame(failed);
        let result = evaluate(self);
        self.unwinding.frames.pop();
        // Blocks must follow those that define their registers.
        let end = self.new_block();
        self.terminate(Terminator::Jump(end));

        self.current = failed;
        let exception = self.take_raised();
        let (value, class) = (self.load(exception), self.int(class as i64));
        let matches = self.runtime(&rt::EXCEPTION_MATCHES, vec![value, class]);
        let (found, other) = (self.new_block(), self.new_block());
        self.branch(matches, found, other);
        let owner = *self.unwinding.scopes.last().expect("the exception has a scope");
        self.current = found;
        self.handled(exception, stop);
        self.unwinding.scopes.push(owner);
        self.current = other;
        self.pass_on(exception);
        self.current = end;
        result
    }

    pub(super) fn with_statement(
        &mut self,
        enter: &'a [Stmt],
        body: &'a [Stmt],
        exit: &'a Expr,
        kind: VarRef,
        error: VarRef,
    ) {
        self.block(enter);
        let (failed, end) = (self.new_block(), self.new_block());
        let (frames, handling) = (self.unwinding.frames.len(), self.unwinding.handling.len());
        self.unwinding.scopes.push(Scope::Exit { call: exit, frames, handling });
        self.push_frame(failed);
        self.block(body);
        self.unwinding.frames.pop();
        self.unwinding.scopes.pop();
        if !self.terminated() {
            self.expr(exit);
            self.terminate(Terminator::Jump(end));
        }

        self.current = failed;
        let exception = self.take_raised();
        self.assign_exception(error, exception);
        let value = self.load(exception);
        let is_type = |class: &typed::ClassLayout| class.info.0.name == "@type";
        let class = self.program.classes.iter().position(is_type).expect("programs with 'with' have it");
        let class = self.int(class as i64);
        let ty = self.runtime(&rt::EXCEPTION_TYPE, vec![value, class]);
        self.replace(kind, (ty, self.exception_type()));
        let suppressed = self.expr(exit);
        let (swallow, go_on) = (self.new_block(), self.new_block());
        self.branch(suppressed, swallow, go_on);
        let owner = *self.unwinding.scopes.last().expect("the exception has a scope");
        self.current = swallow;
        self.handled(exception, end);
        self.unwinding.scopes.push(owner);
        self.current = go_on;
        self.pass_on(exception);
        self.current = end;
    }

    /// Evaluates the arguments for the constructor of a builtin exception, and
    /// stores what the exception must know of them. The arguments are held.
    pub(super) fn init_exception(&mut self, object: Reg, class: typed::Class, args: &[Value], pos: Pos) {
        // As in Python, str() of a KeyError shows the key like repr().
        let is_key_error = class.ancestors().any(|class| class.0.name.trim_start_matches('@') == "KeyError");
        let text = match args {
            [] => self.string(""),
            [arg] => {
                let builtin = if is_key_error { Builtin::Repr } else { Builtin::Str };
                self.owned_text(builtin, *arg, pos)
            }
            _ => self.arguments_text(args, pos),
        };
        self.hold((text, Type::Str));
        let args = self.arguments_text(args, pos);
        self.unhold(text);
        self.runtime_void(&rt::EXCEPTION_INIT, vec![object, text, args]);
    }

    /// Like [`Self::builtin`], for a value that can be a string already.
    fn owned_text(&mut self, builtin: Builtin, value: Value, pos: Pos) -> Reg {
        if (builtin, value.1) == (Builtin::Str, Type::Str) {
            self.retain(value);
            return value.0;
        }
        self.builtin(builtin, value, pos)
    }

    /// The arguments in parentheses, as `repr` shows them.
    fn arguments_text(&mut self, args: &[Value], pos: Pos) -> Reg {
        let size = self.int(16);
        let mut buffer = self.runtime(&rt::STR_BUFFER, vec![size]);
        for (i, arg) in args.iter().enumerate() {
            let before = self.string(if i == 0 { "(" } else { ", " });
            buffer = self.runtime(&rt::STR_APPEND, vec![buffer, before]);
            self.hold((buffer, Type::Str));
            let part = self.owned_text(Builtin::Repr, *arg, pos);
            self.unhold(buffer);
            buffer = self.runtime(&rt::STR_APPEND, vec![buffer, part]);
            self.release((part, Type::Str));
        }
        let after = self.string(if args.is_empty() { "()" } else { ")" });
        self.runtime(&rt::STR_APPEND, vec![buffer, after])
    }
}
