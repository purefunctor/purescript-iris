use oxc_syntax::precedence::Precedence;
use smallvec::SmallVec;
use smol_str::{SmolStr, format_smolstr};

use crate::convert::identifier_is_binding;
use crate::program_text::{Fragment, NameIndex, Op, ProgramText, Tape};
use crate::source_map::OriginMappings;
use crate::tree::{BinaryOperator, ExpressionId, Tree};

pub(crate) struct Writer<'a> {
    text: &'a ProgramText,
    statements: SmallVec<[Fragment; 8]>,
    eager_throw: bool,
    trailing_continue: bool,
    directives: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum BindingCallTarget<'a> {
    Constant(&'a str),
    Assignment(&'a str),
}

impl<'a> Writer<'a> {
    pub(crate) fn new(text: &'a ProgramText) -> Writer<'a> {
        Writer {
            text,
            statements: SmallVec::new(),
            eager_throw: false,
            trailing_continue: false,
            directives: true,
        }
    }
    pub(crate) fn register_name(&self, name: &SmolStr) -> NameIndex {
        self.text.register_name(name)
    }
    pub(crate) fn function_name(&self) -> Option<NameIndex> {
        self.text.function_name()
    }
    fn statement(&mut self, write: impl FnOnce(&mut Tape)) {
        let run = self.text.record(|tape| {
            let start = tape.here();
            tape.op(Op::Indent);
            write(tape);
            tape.op(Op::Line);
            tape.since(start)
        });
        self.statements.push(run);
        self.trailing_continue = false;
    }
    fn variable(
        &mut self,
        kind: &'static str,
        name: &str,
        source: Option<NameIndex>,
        init: Option<&ExpressionId>,
        exported: bool,
    ) {
        self.statement(|tape| {
            if exported {
                tape.map(None);
                tape.literal("export ");
            }
            tape.map(None);
            tape.literal(kind);
            tape.map(source);
            tape.dynamic(name);
            if let Some(init) = init {
                tape.literal(" = ");
                tape.expression(init, Precedence::Comma);
            }
            tape.literal(";");
        });
    }
    pub(crate) fn constant(&mut self, name: &str, value: ExpressionId, exported: bool) {
        self.variable("const ", name, None, Some(&value), exported);
    }
    pub(crate) fn mutable(&mut self, name: &str) {
        self.variable("let ", name, None, None, false);
    }
    pub(crate) fn mutable_value(&mut self, name: &str, value: ExpressionId) {
        self.variable("let ", name, None, Some(&value), false);
    }
    pub(crate) fn constant_object_pattern(
        &mut self,
        names: &[Option<SmolStr>],
        value: ExpressionId,
    ) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("const ");
            tape.map(None);
            tape.literal("{");
            let mut first = true;
            for (index, name) in names.iter().enumerate() {
                let Some(name) = name else { continue };
                tape.literal(if first { " " } else { ", " });
                first = false;
                let field = format_smolstr!("_{}", index + 1);
                if &field != name {
                    tape.map(None);
                    tape.dynamic(&field);
                    tape.literal(": ");
                }
                tape.map(None);
                tape.dynamic(name);
            }
            tape.literal(if first { "} = " } else { " } = " });
            tape.expression(&value, Precedence::Comma);
            tape.literal(";");
        });
    }
    pub(crate) fn assign(&mut self, name: &str, value: ExpressionId) {
        self.statement(|tape| {
            let mark = tape.mark(None);
            tape.op(Op::StatementStart(mark));
            tape.map(None);
            tape.dynamic(name);
            tape.literal(" = ");
            tape.expression(&value, Precedence::Comma);
            tape.literal(";");
        });
    }
    pub(crate) fn expression_statement(&mut self, value: ExpressionId) {
        let wrap = self.directives && self.statements.is_empty() && value.is_string();
        self.statement(|tape| {
            let mark = tape.mark(None);
            tape.op(Op::StatementStart(mark));
            if wrap {
                tape.literal("(");
            }
            tape.expression(&value, Precedence::Lowest);
            tape.literal(if wrap { ");" } else { ";" });
        });
    }
    fn return_value(&mut self, value: ExpressionId, name: Option<NameIndex>) {
        self.statement(|tape| {
            tape.map(name);
            tape.literal("return ");
            tape.expression(&value, Precedence::Lowest);
            tape.literal(";");
        });
    }
    pub(crate) fn return_expression(&mut self, value: ExpressionId) {
        self.return_value(value, None);
    }
    pub(crate) fn return_function(&mut self, value: ExpressionId) {
        self.return_value(value, self.function_name());
    }
    pub(crate) fn break_label(&mut self, label: &str) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("break ");
            tape.map(None);
            tape.dynamic(label);
            tape.literal(";");
        });
    }
    pub(crate) fn break_loop(&mut self) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("break;");
        });
    }
    pub(crate) fn continue_loop(&mut self) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("continue;");
        });
        self.trailing_continue = true;
    }
    pub(crate) fn remove_trailing_continue(&mut self) {
        if self.trailing_continue {
            self.statements.pop();
            self.trailing_continue = false;
        }
    }
    fn body<R>(
        &self,
        directives: bool,
        remove_continue: bool,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> (Fragment, bool, R) {
        let mut child = Writer::new(self.text);
        child.directives = directives;
        let result = render(&mut child);
        if remove_continue {
            child.remove_trailing_continue();
        }
        let block = self.text.record(|tape| {
            let start = tape.here();
            let mark = tape.map(None);
            tape.literal("{");
            if !child.statements.is_empty() {
                tape.op(Op::Line);
                tape.op(Op::Deeper);
                for run in &child.statements {
                    tape.op(Op::Include(*run));
                }
                tape.op(Op::Shallower);
                tape.op(Op::Indent);
            }
            tape.op(Op::Map(mark));
            tape.literal("}");
            tape.since(start)
        });
        (block, child.eager_throw, result)
    }
    fn eager_body<R>(
        &mut self,
        remove_continue: bool,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> (Fragment, R) {
        let (body, throws, result) = self.body(false, remove_continue, render);
        self.eager_throw |= throws;
        (body, result)
    }
    pub(crate) fn function<R>(
        &mut self,
        name: &str,
        source: Option<NameIndex>,
        parameters: &[SmolStr],
        exported: bool,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let _scope = self.text.enter_function_name(source);
        let (body, _, result) = self.body(true, false, render);
        self.statement(|tape| {
            if exported {
                tape.map(None);
                tape.literal("export ");
            }
            tape.map(source);
            tape.literal("function ");
            tape.map(source);
            tape.dynamic(name);
            tape.parameters(parameters, source);
            tape.literal(" ");
            tape.op(Op::Include(body));
        });
        result
    }
    pub(crate) fn constant_arrow<R>(
        &mut self,
        name: &str,
        source: Option<NameIndex>,
        parameters: &[SmolStr],
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let _scope = self.text.enter_function_name(source);
        let (body, _, result) = self.body(true, false, render);
        let arrow = Tree(self.text).block_arrow(source, parameters, body);
        self.variable("const ", name, source, Some(&arrow), false);
        result
    }
    pub(crate) fn arrow<R>(
        &mut self,
        tree: &mut Tree<'a>,
        source: Option<NameIndex>,
        parameters: &[SmolStr],
        render: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>) -> R,
    ) -> (ExpressionId, R) {
        let _scope = self.text.enter_function_name(source);
        let (body, _, result) = self.body(true, false, |writer| render(tree, writer));
        (tree.block_arrow(source, parameters, body), result)
    }
    pub(crate) fn return_arrow<R>(
        &mut self,
        parameters: &[SmolStr],
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let (body, _, result) = self.body(true, false, render);
        let source = self.function_name();
        let arrow = Tree(self.text).block_arrow(source, parameters, body);
        self.return_value(arrow, source);
        result
    }
    pub(crate) fn assign_arrow<R>(
        &mut self,
        name: &str,
        parameters: Vec<SmolStr>,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let _scope = self.text.enter_function_name(None);
        let (body, _, result) = self.body(true, false, render);
        let arrow = Tree(self.text).block_arrow(None, &parameters, body);
        self.assign(name, arrow);
        result
    }
    pub(crate) fn constant_iife<R>(
        &mut self,
        name: &str,
        source: Option<NameIndex>,
        exported: bool,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let _scope = self.text.enter_function_name(source);
        let (body, throws, result) = self.body(true, false, render);
        let tree = Tree(self.text);
        let arrow = tree.block_arrow(source, &[], body);
        let call = tree.named_call(arrow, [], !throws, source);
        self.variable("const ", name, source, Some(&call), exported);
        self.eager_throw |= throws;
        result
    }
    pub(crate) fn binding_call<R>(
        &mut self,
        target: BindingCallTarget<'_>,
        callee: ExpressionId,
        name: ExpressionId,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let _scope = self.text.enter_function_name(None);
        let (body, _, result) = self.body(true, false, render);
        let tree = Tree(self.text);
        let arrow = tree.block_arrow(None, &[], body);
        let call = tree.call(callee, [name, arrow]);
        match target {
            BindingCallTarget::Constant(name) => {
                self.variable("const ", name, None, Some(&call), false)
            }
            BindingCallTarget::Assignment(name) => self.assign(name, call),
        };
        result
    }
    fn conditional(&mut self, condition: ExpressionId, yes: Fragment, no: Option<Fragment>) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("if (");
            tape.expression(&condition, Precedence::Lowest);
            tape.literal(") ");
            tape.op(Op::Include(yes));
            if let Some(no) = no {
                tape.literal(" else ");
                tape.op(Op::Include(no));
            }
        });
    }
    pub(crate) fn if_else<E>(
        &mut self,
        tree: &mut Tree<'a>,
        condition: ExpressionId,
        yes: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>) -> Result<(), E>,
        no: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>) -> Result<(), E>,
    ) -> Result<(), E> {
        self.if_else_with_state(
            tree,
            condition,
            &mut (),
            |tape, writer, ()| yes(tape, writer),
            |tape, writer, ()| no(tape, writer),
        )
    }
    pub(crate) fn if_else_with_state<E, S>(
        &mut self,
        tree: &mut Tree<'a>,
        condition: ExpressionId,
        state: &mut S,
        yes: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>, &mut S) -> Result<(), E>,
        no: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>, &mut S) -> Result<(), E>,
    ) -> Result<(), E> {
        let (yes, result) = self.eager_body(false, |writer| yes(tree, writer, state));
        result?;
        let (no, result) = self.eager_body(false, |writer| no(tree, writer, state));
        result?;
        self.conditional(condition, yes, Some(no));
        Ok(())
    }
    pub(crate) fn if_block<R>(
        &mut self,
        tree: &mut Tree<'a>,
        condition: ExpressionId,
        render: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>) -> R,
    ) -> R {
        let (body, result) = self.eager_body(false, |writer| render(tree, writer));
        self.conditional(condition, body, None);
        result
    }
    pub(crate) fn block<R>(&mut self, render: impl FnOnce(&mut Writer<'a>) -> R) -> R {
        let (body, result) = self.eager_body(false, render);
        self.statement(|tape| tape.op(Op::Include(body)));
        result
    }
    pub(crate) fn labeled_block<R>(
        &mut self,
        label: &str,
        render: impl FnOnce(&mut Writer<'a>) -> R,
    ) -> R {
        let (body, result) = self.eager_body(false, render);
        self.statement(|tape| {
            tape.map(None);
            tape.dynamic(label);
            tape.literal(": ");
            tape.op(Op::Include(body));
        });
        result
    }
    pub(crate) fn while_loop<R>(
        &mut self,
        tree: &mut Tree<'a>,
        condition: ExpressionId,
        render: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>) -> R,
    ) -> R {
        let (body, result) = self.eager_body(false, |writer| render(tree, writer));
        self.statement(|tape| {
            tape.map(None);
            tape.literal("while (");
            tape.expression(&condition, Precedence::Lowest);
            tape.literal(") ");
            tape.op(Op::Include(body));
        });
        result
    }
    pub(crate) fn for_loop<R>(
        &mut self,
        tree: &mut Tree<'a>,
        index: &str,
        start: ExpressionId,
        end: ExpressionId,
        render: impl FnOnce(&mut Tree<'a>, &mut Writer<'a>) -> R,
    ) -> R {
        let (body, result) = self.eager_body(true, |writer| render(tree, writer));
        let test = tree.binary(BinaryOperator::LessThan, tree.identifier(index), end);
        self.statement(|tape| {
            tape.map(None);
            tape.literal("for (");
            tape.map(None);
            tape.literal("let ");
            tape.map(None);
            tape.dynamic(index);
            tape.literal(" = ");
            tape.expression(&start, Precedence::Comma);
            tape.literal("; ");
            tape.expression(&test, Precedence::Lowest);
            tape.literal("; ");
            tape.map(None);
            tape.dynamic(index);
            tape.literal("++) ");
            tape.op(Op::Include(body));
        });
        result
    }
    pub(crate) fn switch<E>(
        &mut self,
        tree: &mut Tree<'a>,
        discriminant: ExpressionId,
        cases: Vec<(ExpressionId, SmolStr)>,
        mut render: impl FnMut(usize, &mut Tree<'a>, &mut Writer<'a>) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut blocks = SmallVec::<[Fragment; 4]>::new();
        for (index, (test, comment)) in cases.into_iter().enumerate() {
            let (body, result) = self.eager_body(false, |writer| render(index, tree, writer));
            result?;
            blocks.push(self.text.record(|tape| {
                let start = tape.here();
                tape.op(Op::Indent);
                tape.literal("// ");
                tape.dynamic(&comment);
                tape.op(Op::Line);
                tape.op(Op::Indent);
                tape.literal("case ");
                tape.expression(&test, Precedence::Lowest);
                tape.literal(": ");
                tape.op(Op::Include(body));
                tape.op(Op::Line);
                tape.since(start)
            }));
        }
        self.statement(|tape| {
            let mark = tape.map(None);
            tape.literal("switch (");
            tape.expression(&discriminant, Precedence::Lowest);
            tape.literal(") ");
            tape.op(Op::Map(mark));
            tape.literal("{");
            if !blocks.is_empty() {
                tape.op(Op::Line);
                tape.op(Op::Deeper);
                for run in blocks {
                    tape.op(Op::Include(run));
                }
                tape.op(Op::Shallower);
                tape.op(Op::Indent);
            }
            tape.op(Op::Map(mark));
            tape.literal("}");
        });
        Ok(())
    }
    pub(crate) fn throw_error(&mut self, message: &str) {
        self.eager_throw = true;
        self.statement(|tape| {
            tape.map(None);
            tape.literal("throw ");
            let mark = tape.map(None);
            tape.literal("new ");
            tape.map(None);
            tape.literal("Error(");
            tape.map(None);
            tape.quoted(message);
            tape.op(Op::Map(mark));
            tape.literal(");");
        });
    }
    pub(crate) fn import_namespace(&mut self, namespace: &str, path: &str) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("import * as ");
            tape.map(None);
            tape.dynamic(namespace);
            tape.literal(" from ");
            tape.map(None);
            tape.quoted(path);
            tape.literal(";");
        });
    }
    pub(crate) fn import_named(&mut self, bindings: &[(&str, &str)], path: &str) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("import {");
            for (index, &(exported, local)) in bindings.iter().enumerate() {
                tape.literal(if index == 0 { " " } else { ", " });
                module_name(tape, exported);
                if local != exported {
                    tape.literal(" as ");
                    tape.map(None);
                    tape.dynamic(local);
                }
            }
            tape.literal(if bindings.is_empty() { "} from " } else { " } from " });
            tape.map(None);
            tape.quoted(path);
            tape.literal(";");
        });
    }
    pub(crate) fn export(&mut self, local: &str, exported: &str) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("export { ");
            module_name(tape, local);
            if local != exported {
                tape.literal(" as ");
                module_name(tape, exported);
            }
            tape.literal(" };");
        });
    }
    pub(crate) fn export_from(&mut self, specifiers: Vec<String>, path: &str) {
        self.statement(|tape| {
            tape.map(None);
            tape.literal("export {");
            for (index, name) in specifiers.iter().enumerate() {
                tape.literal(if index == 0 { " " } else { ", " });
                module_name(tape, name);
            }
            tape.literal(if specifiers.is_empty() { "} from " } else { " } from " });
            tape.map(None);
            tape.quoted(path);
            tape.literal(";");
        });
    }
    pub(crate) fn blank(&mut self) {}
    pub(crate) fn prepend(&mut self, render: impl FnOnce(&mut Writer<'a>)) {
        let mut prefix = Writer::new(self.text);
        render(&mut prefix);
        prefix.statements.append(&mut self.statements);
        self.statements = prefix.statements;
    }
    pub(crate) fn finish(self) -> String {
        self.text.finish(&self.statements, false).0
    }
    pub(crate) fn finish_with_mappings(self) -> (String, OriginMappings) {
        self.text.finish(&self.statements, true)
    }
}

fn module_name(tape: &mut Tape, name: &str) {
    tape.map(None);
    if identifier_is_binding(name) {
        tape.dynamic(name);
    } else {
        tape.quoted(name);
    }
}
