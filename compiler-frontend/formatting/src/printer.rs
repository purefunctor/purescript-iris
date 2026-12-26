use std::ops::Range;

use lexing::Lexed;
use syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::layout::{self, Choice, Document};
use crate::{Config, Context, FormatError, Gap, spacing, trivia};

use SyntaxKind::*;

struct Tree {
    kind: SyntaxKind,
    start: usize,
    end: usize,
    children: Range<usize>,
    ends_offside: bool,
    bracketed: bool,
    document: Option<Document>,
}

impl Tree {
    fn new(kind: SyntaxKind, start: usize) -> Tree {
        Tree {
            kind,
            start,
            end: start,
            children: 0..0,
            ends_offside: false,
            bracketed: matches!(kind, ExpressionArray | ExpressionRecord | ExpressionParenthesized),
            document: None,
        }
    }

    fn is_empty(&self) -> bool {
        self.start == self.end
    }

    fn document(&self) -> Document {
        self.document.clone().expect("invariant violated: child document is complete")
    }

    fn owns_break(&self) -> bool {
        is_block(self.kind) || self.kind == Conditionals
    }

    fn hangs_from_operator(&self) -> bool {
        matches!(self.kind, ExpressionLambda | ExpressionDo | ExpressionAdo | ExpressionCaseOf)
    }
}

struct Printer<'source> {
    lexed: &'source Lexed<'source>,
    contexts: Vec<Context>,
    trees: Vec<Tree>,
    config: &'source Config,
}

pub(super) fn render(
    root: &SyntaxNode,
    lexed: &Lexed<'_>,
    config: &Config,
) -> Result<(String, Vec<Context>), FormatError> {
    let mut trees = vec![Tree::new(root.kind(), 0)];
    let mut contexts = vec![Context::default(); lexed.len()];
    let mut pending = vec![(0, root.clone(), Context::default())];
    while let Some((index, node, context)) = pending.pop() {
        let context = context.enter(node.kind());
        let first = trees.len();
        for element in node.children_with_tokens() {
            let kind = element.kind();
            if matches!(kind, Annotation | Qualifier) {
                continue;
            }
            let start = lexed.first_text_start_from(element.text_range().start().into());
            let mut tree = Tree::new(kind, start);
            match element {
                SyntaxElement::Node(child) => pending.push((trees.len(), child, context)),
                SyntaxElement::Token(_) if !kind.is_layout_token() => {
                    tree.end += 1;
                    contexts[start] = context;
                }
                _ => {}
            }
            trees.push(tree);
        }
        trees[index].children = first..trees.len();
    }
    let mut printer = Printer { lexed, contexts, config, trees };
    for index in (0..printer.trees.len()).rev() {
        printer.finish(index)?;
    }
    let document = Document::concat([
        printer.boundary(0, Gap::Tight)?,
        printer.tree(&printer.trees[0])?,
        printer.boundary(lexed.end_of_file_index(), Gap::Hard(1))?,
    ]);
    Ok((layout::render(&document, config.line_width, config.indent_width), printer.contexts))
}

impl Printer<'_> {
    fn elements(&self, tree: &Tree) -> Vec<&Tree> {
        self.trees[tree.children.clone()]
            .iter()
            .filter(|child| !child.kind.is_layout_token() && child.kind != END_OF_FILE)
            .collect()
    }

    fn finish(&mut self, index: usize) -> Result<(), FormatError> {
        let range = self.trees[index].children.clone();
        if range.is_empty() {
            return Ok(());
        }
        let (parents, children) = self.trees.split_at_mut(range.start);
        let tree = &mut parents[index];
        let children = &children[..tree.children.len()];
        let mut atoms = children.iter().filter(|child| !child.is_empty());
        if let Some(first) = atoms.next() {
            tree.start = first.start;
            tree.end = atoms.next_back().unwrap_or(first).end;
        }
        let last = children
            .iter()
            .rfind(|child| !child.kind.is_layout_token() && child.kind != END_OF_FILE);
        tree.ends_offside = if is_block(tree.kind) {
            !tree.is_empty()
        } else {
            last.is_some_and(|child| child.ends_offside)
        };
        if tree.kind == ExpressionTermArgument {
            tree.bracketed = last.is_some_and(|child| child.bracketed);
        }
        let kind = tree.kind;
        for child in range.clone() {
            let node = &self.trees[child];
            if node.kind.is_layout_token() || node.kind == END_OF_FILE {
                continue;
            }
            if matches!(kind, TypeArrow | TypeConstrained)
                && child + 1 == range.end
                && matches!(node.kind, TypeArrow | TypeConstrained)
            {
                continue;
            }
            if kind == ExpressionElse && node.kind == ExpressionIfThenElse && range.len() == 1 {
                let (comments, _) = trivia(self.lexed.annotation(node.start).unwrap_or_default())?;
                if !comments.iter().any(|comment| comment.forces_line()) {
                    continue;
                }
            }
            if node.kind == ExpressionElse
                && let [nested] = self.elements(node).as_slice()
                && nested.document.is_none()
            {
                continue;
            }
            self.trees[child].document = Some(self.tree(node)?);
        }
        Ok(())
    }

    fn indent(&self) -> usize {
        self.config.indent_width
    }

    fn token(&self, index: usize) -> Document {
        let qualifier = self.lexed.qualifier(index).unwrap_or_default();
        let text = self.config.token_text(self.lexed, &self.contexts[index], index);
        Document::verbatim(&format!("{qualifier}{text}"))
    }

    fn gap(&self, gap: Gap) -> Document {
        match gap {
            Gap::Tight => Document::empty(),
            Gap::Space => Document::text(" "),
            Gap::BrokenSpace => Document::switch(Document::empty(), Document::text(" ")),
            Gap::Soft => Document::line(),
            Gap::SoftEmpty => Document::line_or_empty(),
            Gap::Hard(lines) => Document::newlines(lines),
        }
    }

    fn forces_line(&self, index: usize) -> Result<bool, FormatError> {
        let (comments, _) = trivia(self.lexed.annotation(index).unwrap_or_default())?;
        Ok(comments.last().is_some_and(|comment| comment.forces_line()))
    }

    fn boundary(&self, index: usize, gap: Gap) -> Result<Document, FormatError> {
        let (comments, whitespace) = trivia(self.lexed.annotation(index).unwrap_or_default())?;
        let mut documents = Vec::new();
        let mut forced_line = false;
        for (comment_index, comment) in comments.iter().enumerate() {
            let lines = comment.whitespace.matches('\n').count().min(2);
            let separator = if index == 0 && comment_index == 0 {
                Gap::Tight
            } else if lines > 0 || forced_line {
                let required = match gap {
                    Gap::Hard(required) if comment_index == 0 => required,
                    _ => 1,
                };
                Gap::Hard(lines.max(required))
            } else {
                Gap::Space
            };
            documents.push(self.gap(separator));
            documents.push(if comment.line {
                Document::line_comment(&comment.text)
            } else {
                Document::verbatim(&comment.text)
            });
            forced_line = comment.line;
        }
        let gap = match comments.last() {
            None => gap,
            Some(comment) if comment.forces_line() => {
                Gap::Hard(whitespace.matches('\n').count().clamp(1, 2))
            }
            Some(_) if matches!(gap, Gap::Tight | Gap::Space | Gap::BrokenSpace) => Gap::Space,
            Some(_) => gap,
        };
        documents.push(self.gap(gap));
        let document = Document::concat(documents);
        let separates = index > 0
            && matches!(gap, Gap::Soft | Gap::SoftEmpty)
            && matches!(
                self.lexed.kind(index - 1),
                COMMA
                    | PIPE
                    | EQUAL
                    | RIGHT_ARROW
                    | LEFT_ARROW
                    | RIGHT_THICK_ARROW
                    | LEFT_THICK_ARROW
                    | DOUBLE_COLON
                    | COLON
                    | PERIOD
                    | OPERATOR
                    | MINUS
            );
        if separates && self.forces_line(index - 1)? {
            return Ok(document.group());
        }
        Ok(document)
    }

    fn fixed_gap(&self, index: usize) -> Gap {
        let previous = self.lexed.kind(index - 1);
        let current = self.lexed.kind(index);
        let context = &self.contexts[index];
        if (previous == COMMA
            && matches!(
                self.contexts[index - 1].parent,
                Some(PatternGuarded | ClassFunctionalDependencies)
            ))
            || (current == PIPE && context.dependencies)
            || (previous == RIGHT_THICK_ARROW && context.instance_head)
            || (previous == LEFT_THICK_ARROW && context.class_head)
        {
            return Gap::Soft;
        }
        spacing(self.lexed, &self.contexts, index)
    }

    fn closes(&self, tree: &Tree) -> bool {
        matches!(
            self.lexed.kind(tree.start),
            COMMA | RIGHT_PARENTHESIS | RIGHT_SQUARE | RIGHT_CURLY | IN | THEN | ELSE
        )
    }

    fn element_gap(&self, previous: &Tree, element: &Tree) -> Gap {
        if previous.ends_offside && !self.closes(element) {
            Gap::Hard(1)
        } else {
            self.fixed_gap(element.start)
        }
    }

    fn sequence(
        &self,
        elements: &[&Tree],
        separator: impl Fn(&Tree) -> Gap,
    ) -> Result<Document, FormatError> {
        let mut documents = Vec::new();
        for (position, element) in elements.iter().filter(|tree| !tree.is_empty()).enumerate() {
            if position > 0 && !element.owns_break() {
                documents.push(self.boundary(element.start, separator(element))?);
            }
            documents.push(element.document());
        }
        Ok(Document::concat(documents))
    }

    fn statements(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        self.sequence(elements, |element| {
            let annotation = self.lexed.annotation(element.start).unwrap_or_default();
            let whitespace = annotation.len() - annotation.trim_start().len();
            Gap::Hard(annotation[..whitespace].matches('\n').count().clamp(1, 2))
        })
    }

    fn block(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let Some(first) = elements.iter().find(|element| !element.is_empty()) else {
            return Ok(Document::empty());
        };
        let body = self.boundary(first.start, Gap::Hard(1))?.append(self.statements(elements)?);
        Ok(body.block())
    }

    fn spaced(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let elements = elements.iter().copied().filter(|tree| !tree.is_empty());
        let elements = elements.collect::<Vec<_>>();
        let mut documents = Vec::new();
        let mut soft = false;
        for (position, element) in elements.iter().enumerate() {
            if position > 0 && !element.owns_break() {
                let gap = self.element_gap(elements[position - 1], element);
                soft |= matches!(gap, Gap::Soft | Gap::SoftEmpty);
                documents.push(self.boundary(element.start, gap)?.nest(self.indent()));
            }
            let document = element.document();
            let last = position + 1 == elements.len();
            documents.push(if last { document } else { document.continued() });
        }
        let document = Document::concat(documents);
        Ok(if soft { document.group() } else { document })
    }

    fn application(&self, elements: &[&Tree], head_length: usize) -> Result<Document, FormatError> {
        let (head, tail) = elements.split_at(head_length.min(elements.len()));
        let tail = tail.iter().copied().filter(|tree| !tree.is_empty()).collect::<Vec<_>>();
        if tail.is_empty() {
            return self.spaced(head);
        }
        let mut documents = Vec::new();
        for (position, element) in tail.iter().enumerate() {
            let previous =
                if position == 0 { head.last().copied() } else { Some(tail[position - 1]) };
            let gap = if previous.is_some_and(|tree| tree.ends_offside) {
                Gap::Hard(1)
            } else {
                Gap::Soft
            };
            documents.push(self.boundary(element.start, gap)?);
            documents.push(element.document());
        }
        let tail = Document::concat(documents).nest(self.indent());
        Ok(self.spaced(head)?.append(tail).own_line_group())
    }

    fn call(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let [function, arguments @ ..] = elements else {
            unreachable!("invariant violated: validated application has a function");
        };
        let mut items = vec![function.document()];
        for argument in arguments {
            let separator = self.boundary(argument.start, Gap::Soft)?;
            items.push(if argument.bracketed { separator.hang_point() } else { separator });
            items.push(argument.document());
        }
        Ok(Document::fill(items))
    }

    fn operators(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let [first, pairs @ ..] = elements else {
            unreachable!("invariant violated: operator chains have operands");
        };
        let head = first.document();
        if pairs.is_empty() {
            return Ok(head);
        }
        let mut prefix = vec![head.clone()];
        let mut leading = Vec::new();
        let mut last_operand = Document::empty();
        let mut last_pair = Document::empty();
        for pair in pairs.chunks(2) {
            let [operator, operand] = pair else {
                unreachable!("invariant violated: operators are followed by operands");
            };
            let operator_document = operator.document();
            let operand_document = operand.document();
            let before_operand = self.boundary(operand.start, Gap::Space)?;
            prefix.push(last_operand);
            prefix.push(self.boundary(operator.start, Gap::Space)?);
            prefix.push(operator_document.clone());
            prefix.push(before_operand.clone());
            last_operand = operand_document.clone();
            last_pair = Document::concat([
                operator_document.clone(),
                before_operand.clone(),
                operand_document.clone(),
            ]);
            let operand_document = if operand.hangs_from_operator() {
                operand_document
            } else {
                operand_document.align()
            };
            leading.push(Document::concat([
                self.boundary(operator.start, Gap::Soft)?,
                operator_document,
                before_operand,
                operand_document,
            ]));
        }
        let prefix = Document::concat(prefix);
        let flat = prefix.clone().append(last_operand.clone()).flat();
        let hanging = prefix.flat().append(last_operand.hanging(last_pair));
        let leading =
            head.nest(self.indent()).append(Document::concat(leading).nest(self.indent()));
        Ok(Document::select(Choice::FirstFitting, vec![flat, hanging, leading]))
    }

    fn arrows(&self, tree: &Tree) -> Result<Document, FormatError> {
        let mut elements = self.elements(tree);
        while elements.last().is_some_and(|tree| matches!(tree.kind, TypeArrow | TypeConstrained)) {
            let last = elements.pop().unwrap();
            elements.extend(self.elements(last));
        }
        let [first, rest @ ..] = elements.as_slice() else {
            unreachable!("invariant violated: arrow chains have operands");
        };
        let mut tail = Vec::new();
        for (position, element) in rest.iter().enumerate() {
            let gap = if position % 2 == 0 {
                self.element_gap(elements[position], element)
            } else {
                Gap::Soft
            };
            tail.push(self.boundary(element.start, gap)?);
            tail.push(element.document());
        }
        let tail = Document::concat(tail).group();
        Ok(first.document().append(tail).own_line_group())
    }

    fn delimited(&self, tree: &Tree, grouped: bool) -> Result<Document, FormatError> {
        let elements = self.elements(tree);
        let opening = elements
            .iter()
            .position(|tree| matches!(tree.kind, LEFT_PARENTHESIS | LEFT_SQUARE | LEFT_CURLY));
        let closing = elements
            .iter()
            .rposition(|tree| matches!(tree.kind, RIGHT_PARENTHESIS | RIGHT_SQUARE | RIGHT_CURLY));
        let Some((opening, closing)) = opening.zip(closing) else {
            return self.spaced(&elements);
        };
        let opener = elements[opening];
        let items = elements[opening + 1..closing].iter().flat_map(|element| {
            if element.kind == TypeRowTail { self.elements(element) } else { vec![*element] }
        });
        let items = items.collect::<Vec<_>>();
        let mut documents = vec![opener.document()];
        for (position, item) in items.iter().enumerate() {
            let gap = if position == 0 {
                if opener.kind == LEFT_PARENTHESIS { Gap::BrokenSpace } else { Gap::Space }
            } else if item.kind == COMMA {
                Gap::SoftEmpty
            } else if item.kind == PIPE {
                Gap::Soft
            } else {
                self.fixed_gap(item.start)
            };
            let boundary = self.boundary(item.start, gap)?;
            let document = item.document();
            documents.push(if matches!(item.kind, COMMA | PIPE) {
                boundary.append(document)
            } else if position > 0 && items[position - 1].kind == PIPE {
                boundary.append(document.align()).nest(2)
            } else {
                boundary.append(document).nest(2)
            });
        }
        let edge = if items.is_empty() {
            Gap::Tight
        } else if matches!(opener.kind, LEFT_CURLY | LEFT_SQUARE) {
            Gap::Soft
        } else {
            Gap::SoftEmpty
        };
        documents.push(self.boundary(elements[closing].start, edge)?);
        documents.push(elements[closing].document());
        let inner = Document::concat(documents);
        let mut document = if grouped {
            Document::select(
                Choice::FirstFitting,
                vec![inner.clone().flat(), inner.align().starts_line()],
            )
        } else {
            inner.align()
        };
        if opening > 0 {
            document = Document::concat([
                self.spaced(&elements[..opening])?,
                self.boundary(opener.start, Gap::Space)?,
                document,
            ]);
        }
        if let Some(next) = elements.get(closing + 1) {
            let suffix = self
                .boundary(next.start, self.fixed_gap(next.start))?
                .append(self.spaced(&elements[closing + 1..])?);
            document = document.append(suffix.nest(self.indent()));
        }
        Ok(document)
    }

    fn right_hand_side(&self, expression: &Tree) -> Result<Document, FormatError> {
        let document = expression.document();
        let wrapped = self
            .boundary(expression.start, Gap::Hard(1))?
            .append(document.clone())
            .nest(self.indent());
        if self.forces_line(expression.start)? {
            return Ok(wrapped);
        }
        let attached = self.boundary(expression.start, Gap::Space)?.append(document);
        Ok(Document::select(Choice::Fullest, vec![attached, wrapped]))
    }

    fn data_equation(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let Some(separator) = elements.iter().position(|tree| tree.kind == EQUAL) else {
            return self.spaced(elements);
        };
        let (head, tail) = elements.split_at(separator);
        let mut documents = Vec::new();
        for element in tail {
            let gap = if matches!(element.kind, EQUAL | PIPE) {
                Gap::Soft
            } else {
                self.fixed_gap(element.start)
            };
            documents.push(self.boundary(element.start, gap)?);
            let document = element.document();
            documents.push(if element.kind == DataConstructor {
                document.align()
            } else {
                document
            });
        }
        let tail = Document::concat(documents).nest(self.indent());
        Ok(self.spaced(head)?.append(tail).group())
    }

    fn newtype_equation(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        match elements.iter().position(|tree| tree.kind == EQUAL) {
            Some(separator) => self.equation(&elements[..=separator], &elements[separator + 1..]),
            None => self.spaced(elements),
        }
    }

    fn equation(&self, head: &[&Tree], tail: &[&Tree]) -> Result<Document, FormatError> {
        let [expression] = tail else {
            return self.spaced(&[head, tail].concat());
        };
        let head = self.spaced(head)?;
        if expression.kind != WhereExpression {
            return Ok(head.append(self.right_hand_side(expression)?));
        }
        let (expression, where_keyword, bindings) = match self.elements(expression).as_slice() {
            [expression] => return Ok(head.append(self.right_hand_side(expression)?)),
            [expression, where_keyword, bindings] => (*expression, *where_keyword, *bindings),
            _ => unreachable!(
                "invariant violated: validated where expression has one or three elements"
            ),
        };
        let bindings = self.elements(bindings);
        let Some(first) = bindings.iter().find(|binding| !binding.is_empty()) else {
            unreachable!("invariant violated: validated where expression has bindings");
        };
        let expression = head.append(self.right_hand_side(expression)?);
        let bindings = Document::concat([
            self.boundary(where_keyword.start, Gap::Hard(1))?,
            where_keyword.document(),
            self.boundary(first.start, Gap::Hard(1))?,
            self.statements(&bindings)?,
        ]);
        Ok(expression.append(bindings.nest(self.indent())))
    }

    fn lambda(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let [backslash, binders, arrow, body] = elements[..] else {
            unreachable!("invariant violated: validated lambda has four elements");
        };
        let header = self.spaced(&[backslash, binders, arrow])?;
        let body_document = body.document();
        let broken = self.boundary(body.start, Gap::Soft)?.append(body_document.clone()).block();
        let body = if self.forces_line(body.start)? {
            broken
        } else {
            let attached = self.boundary(body.start, Gap::Space)?.append(body_document.clone());
            Document::select(Choice::FirstFitting, vec![attached.hanging(body_document), broken])
        };
        Ok(header.append(body).group())
    }

    fn conditional(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let mut documents = Vec::new();
        let mut clauses = elements.to_vec();
        let mut leading_else: Option<&Tree> = None;
        loop {
            let [if_keyword, condition, then_keyword, consequent, else_keyword, alternative] =
                clauses[..]
            else {
                unreachable!("invariant violated: validated conditional has six elements");
            };
            let head = match leading_else.take() {
                Some(keyword) => {
                    documents.push(self.boundary(keyword.start, Gap::Soft)?);
                    self.spaced(&[keyword, if_keyword])?
                }
                None => if_keyword.document(),
            };
            documents.push(head.append(self.right_hand_side(condition)?));
            documents.push(self.boundary(then_keyword.start, Gap::Soft)?);
            documents.push(then_keyword.document().append(self.right_hand_side(consequent)?));
            if alternative.document.is_none() {
                leading_else = Some(else_keyword);
                clauses = self.elements(self.elements(alternative)[0]);
                continue;
            }
            documents.push(self.boundary(else_keyword.start, Gap::Soft)?);
            documents.push(else_keyword.document().append(self.right_hand_side(alternative)?));
            return Ok(Document::concat(documents).own_line_group());
        }
    }

    fn case_expression(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let [case_keyword, trunk, of_keyword, branches] = elements[..] else {
            unreachable!("invariant violated: validated case expression has four elements");
        };
        let case_document = case_keyword.document();
        let of_document = of_keyword.document();
        let items = self.elements(trunk);
        let mut scrutinees = Vec::new();
        for (position, item) in items.iter().enumerate() {
            if position > 0 {
                let gap =
                    if item.kind == COMMA { Gap::SoftEmpty } else { self.fixed_gap(item.start) };
                scrutinees.push(self.boundary(item.start, gap)?);
            }
            let follows_comma = position > 0 && items[position - 1].kind == COMMA;
            let document = item.document();
            scrutinees.push(if follows_comma { document.nest(2) } else { document });
        }
        let scrutinees = Document::concat(scrutinees);
        let header = Document::concat([
            case_document.clone(),
            self.boundary(trunk.start, Gap::Space)?,
            scrutinees.clone(),
            self.boundary(of_keyword.start, Gap::Space)?,
            of_document.clone(),
        ]);
        let trunk = self.boundary(trunk.start, Gap::Hard(1))?.append(scrutinees.group());
        let broken_header = Document::concat([
            case_document,
            trunk.nest(self.indent()),
            self.boundary(of_keyword.start, Gap::Hard(1))?,
            of_document,
        ]);
        let branches = branches.document();
        Ok(Document::select(
            Choice::FirstFitting,
            vec![
                header.flat().append(branches.clone()),
                broken_header.starts_line().append(branches),
            ],
        ))
    }

    fn let_expression(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let [let_keyword, bindings, in_keyword, result] = elements[..] else {
            unreachable!("invariant violated: validated let expression has four elements");
        };
        let result = self.boundary(result.start, Gap::Hard(1))?.append(result.document());
        let document = Document::concat([
            let_keyword.document(),
            bindings.document(),
            self.boundary(in_keyword.start, Gap::Hard(1))?,
            in_keyword.document(),
            result.nest(self.indent()),
        ]);
        Ok(document.starts_line())
    }

    fn do_let_statement(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let block = self.spaced(elements)?;
        let [let_keyword, bindings] = elements[..] else {
            return Ok(block);
        };
        let statements = self.elements(bindings);
        let mut statements = statements.iter().filter(|statement| !statement.is_empty());
        let (Some(binding), None) = (statements.next(), statements.next()) else {
            return Ok(block);
        };
        let inline = Document::concat([
            let_keyword.document(),
            self.boundary(binding.start, Gap::Space)?,
            binding.document(),
        ]);
        Ok(Document::select(Choice::FirstFitting, vec![inline.flat(), block]))
    }

    fn ado_expression(&self, elements: &[&Tree]) -> Result<Document, FormatError> {
        let [ado_keyword, statements, in_keyword, result] = elements[..] else {
            unreachable!("invariant violated: validated ado expression has four elements");
        };
        let statements = self.elements(statements);
        let first = statements.iter().find(|statement| !statement.is_empty());
        let body = match first {
            Some(first) => {
                self.boundary(first.start, Gap::Hard(1))?.append(self.statements(&statements)?)
            }
            None => Document::empty(),
        };
        let gap = if first.is_some() { Gap::Hard(1) } else { Gap::Space };
        let body = Document::concat([
            body,
            self.boundary(in_keyword.start, gap)?,
            in_keyword.document(),
            self.right_hand_side(result)?,
        ]);
        Ok(ado_keyword.document().append(body.block()))
    }

    fn declaration(&self, elements: &[&Tree], head_length: usize) -> Result<Document, FormatError> {
        let (body, elements) = match elements.split_last() {
            Some((body, elements)) if is_block(body.kind) => (Some(*body), elements),
            _ => (None, elements),
        };
        let (head, tail) = elements.split_at(head_length);
        let mut documents = Vec::new();
        let mut clause = Vec::new();
        for (position, element) in tail.iter().enumerate() {
            let previous = if position == 0 { head[head.len() - 1] } else { tail[position - 1] };
            let target = if element.kind == ClassFunctionalDependencies || !clause.is_empty() {
                &mut clause
            } else {
                &mut documents
            };
            target.push(self.boundary(element.start, self.element_gap(previous, element))?);
            target.push(element.document());
        }
        let tail = Document::concat(documents).nest(self.indent());
        let clause = Document::concat(clause).nest(self.indent()).group();
        let header = match head {
            [keyword, constraints] if constraints.kind == ClassConstraints => {
                let keyword = keyword.document();
                let constraints_document = self.delimited(constraints, false)?;
                let inline = Document::concat([
                    keyword.clone(),
                    self.boundary(constraints.start, Gap::Space)?,
                    constraints_document.clone(),
                    tail.clone(),
                ]);
                let broken = Document::concat([
                    keyword,
                    self.boundary(constraints.start, Gap::Hard(1))?.nest(self.indent()),
                    constraints_document,
                    tail.group(),
                ]);
                Document::select(Choice::FirstFitting, vec![inline.flat(), broken])
            }
            _ => self.spaced(head)?.append(tail).group(),
        };
        let body = match body {
            Some(body) => body.document(),
            None => Document::empty(),
        };
        Ok(Document::concat([header, clause, body]))
    }

    fn tree(&self, tree: &Tree) -> Result<Document, FormatError> {
        if tree.children.is_empty() {
            return Ok(if tree.is_empty() { Document::empty() } else { self.token(tree.start) });
        }
        let mut elements = self.elements(tree);
        match tree.kind {
            Module => self.sequence(&elements, |_| Gap::Hard(2)),
            ModuleImports | ModuleStatements => self.statements(&elements),
            ImportType | ExportType => {
                let document = self.sequence(&elements, |current| {
                    if current.kind == TypeItemsList {
                        Gap::BrokenSpace
                    } else {
                        self.fixed_gap(current.start)
                    }
                })?;
                Ok(document.group())
            }
            DoStatements | CaseBranches | LetBindingStatements | ClassStatements
            | InstanceStatements | Conditionals => self.block(&elements),
            ExpressionApplicationChain => self.call(&elements),
            TypeApplicationChain
            | ExpressionRecordUpdate
            | RecordUpdateBranch
            | BinderConstructor
            | InstanceHead
            | ClassHead
            | FunctionBinders
            | DataConstructor => self.application(&elements, 1),
            ExpressionOperatorChain
            | ExpressionInfixChain
            | TypeOperatorChain
            | BinderOperatorChain => {
                let elements = elements.into_iter().flat_map(|tree| {
                    if matches!(
                        tree.kind,
                        ExpressionOperatorPair
                            | ExpressionInfixPair
                            | TypeOperatorPair
                            | BinderOperatorPair
                    ) {
                        self.elements(tree)
                    } else {
                        vec![tree]
                    }
                });
                self.operators(&elements.collect::<Vec<_>>())
            }
            TypeArrow | TypeConstrained => self.arrows(tree),
            FunctionalDependencyDetermined | FunctionalDependencyDetermines => {
                let mut documents = Vec::new();
                for (position, element) in elements.iter().enumerate() {
                    if position > 0 {
                        let gap = if element.kind == RIGHT_ARROW { Gap::Soft } else { Gap::Space };
                        documents.push(self.boundary(element.start, gap)?.nest(self.indent()));
                    }
                    documents.push(element.document());
                }
                Ok(Document::concat(documents).group())
            }
            DataEquation | NewtypeEquation => {
                let clauses = elements.iter().position(|tree| tree.kind == DeriveClause);
                let (equation, clauses) = elements.split_at(clauses.unwrap_or(elements.len()));
                let mut documents = vec![if tree.kind == DataEquation {
                    self.data_equation(equation)?
                } else {
                    self.newtype_equation(equation)?
                }];
                for clause in clauses {
                    let boundary = self.boundary(clause.start, Gap::Hard(1))?;
                    documents.push(boundary.append(clause.document()).nest(self.indent()));
                }
                Ok(Document::concat(documents))
            }
            DeriveClause => self.delimited(tree, true),
            TypeForall => {
                let [head @ .., body] = elements.as_slice() else {
                    unreachable!("invariant violated: validated forall has a body");
                };
                let body = self.boundary(body.start, Gap::Soft)?.append(body.document());
                Ok(self.spaced(head)?.append(body).own_line_group())
            }
            ExportList | TypeItemsList => self.delimited(tree, false),
            ExpressionArray
            | ExpressionRecord
            | BinderArray
            | BinderRecord
            | TypeRecord
            | TypeRow
            | RecordUpdates
            | ExpressionParenthesized
            | BinderParenthesized
            | TypeParenthesized
            | ImportList
            | InstanceConstraints
            | ClassConstraints => self.delimited(tree, true),
            ExpressionIfThenElse => self.conditional(&elements),
            ExpressionCaseOf => self.case_expression(&elements),
            ExpressionLambda => self.lambda(&elements),
            ExpressionLetIn => self.let_expression(&elements),
            DoStatementLet => self.do_let_statement(&elements),
            ExpressionAdo => self.ado_expression(&elements),
            ValueEquation
            | LetBindingEquation
            | LetBindingPattern
            | InstanceEquationStatement
            | CaseBranch => {
                if let Some(last) = elements.pop_if(|tree| tree.kind == Unconditional) {
                    elements.extend(self.elements(last));
                }
                match elements.iter().position(|tree| matches!(tree.kind, EQUAL | RIGHT_ARROW)) {
                    Some(separator) => {
                        self.equation(&elements[..=separator], &elements[separator + 1..])
                    }
                    None => self.spaced(&elements),
                }
            }
            ValueSignature
            | LetBindingSignature
            | InstanceSignatureStatement
            | ClassMemberStatement
            | TypeSynonymSignature
            | DataSignature
            | NewtypeSignature
            | ClassSignature
            | ForeignImportDataDeclaration
            | ForeignImportValueDeclaration
            | ExpressionTyped
            | BinderTyped
            | TypeKinded
            | TypeRowItem
            | RecordField
            | RecordUpdateLeaf
            | DoStatementBind
            | PatternGuardBinder
            | PatternGuarded
            | TypeSynonymEquation => {
                if elements.first().is_some_and(|tree| tree.kind == LEFT_PARENTHESIS) {
                    return self.delimited(tree, true);
                }
                let separator = elements.iter().position(|tree| {
                    matches!(
                        tree.kind,
                        DOUBLE_COLON | COLON | EQUAL | LEFT_ARROW | RIGHT_ARROW | PERIOD
                    )
                });
                match separator {
                    Some(separator) => {
                        self.equation(&elements[..=separator], &elements[separator + 1..])
                    }
                    None => self.spaced(&elements),
                }
            }
            InstanceChain => self.sequence(&elements, |_| Gap::Hard(1)),
            ClassDeclaration => {
                let parenthesized = elements.get(1).is_some_and(|tree| {
                    tree.kind == ClassConstraints
                        && self.trees[tree.children.clone()]
                            .first()
                            .is_some_and(|tree| tree.kind == LEFT_PARENTHESIS)
                });
                self.declaration(&elements, if parenthesized { 2 } else { 1 })
            }
            InstanceDeclaration | DeriveDeclaration => {
                if let [else_keyword, rest @ ..] = elements.as_slice()
                    && let [first, ..] = rest
                    && else_keyword.kind == ELSE
                    && self.trees[tree.children.clone()]
                        .iter()
                        .any(|tree| tree.kind == LAYOUT_SEPARATOR)
                {
                    let rest = self.boundary(first.start, Gap::Hard(1))?.append(self.spaced(rest)?);
                    return Ok(else_keyword.document().append(rest));
                }
                let head = elements.iter().position(|tree| tree.kind == InstanceHead);
                let constrained = head.is_some_and(|head| {
                    elements[..head].iter().any(|tree| tree.kind == InstanceConstraints)
                });
                match head {
                    Some(head) if constrained => self.declaration(&elements, head),
                    _ => self.spaced(&elements),
                }
            }
            ModuleHeader | ImportStatement => self.application(&elements, 2),
            _ => self.spaced(&elements),
        }
    }
}

fn is_block(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        DoStatements | CaseBranches | LetBindingStatements | ClassStatements | InstanceStatements
    )
}
