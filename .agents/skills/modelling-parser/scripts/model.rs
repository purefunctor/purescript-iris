mod trace {
    use std::cell::RefCell;

    use super::RULES;

    #[derive(Default, Clone)]
    struct Cost {
        calls: usize,
        looks: usize,
        repeats: usize,
        starts: usize,
        cancels: usize,
        rewound: usize,
    }

    #[derive(Default)]
    struct Profile {
        costs: Vec<Cost>,
        stack: Vec<usize>,
        depth: usize,
        previous: Option<(usize, usize)>,
        advances: usize,
    }

    thread_local! {
        static PROFILE: RefCell<Profile> = RefCell::new(Profile {
            costs: vec![Cost::default(); RULES.len()],
            ..Profile::default()
        });
    }

    pub struct Frame;

    pub fn enter(rule: usize) -> Frame {
        PROFILE.with_borrow_mut(|p| {
            p.stack.push(rule);
            p.depth = p.depth.max(p.stack.len());
            p.costs[rule].calls += 1;
            p.previous = None;
        });
        Frame
    }

    impl Drop for Frame {
        fn drop(&mut self) {
            PROFILE.with_borrow_mut(|p| {
                p.stack.pop().unwrap();
                p.previous = None;
            });
        }
    }

    pub fn look(position: usize, offset: usize) {
        PROFILE.with_borrow_mut(|p| {
            let cost = &mut p.costs[*p.stack.last().unwrap()];
            cost.looks += 1;
            let key = (position, offset);
            cost.repeats += usize::from(p.previous.replace(key) == Some(key));
        });
    }

    pub fn advance() {
        PROFILE.with_borrow_mut(|p| p.advances += 1);
    }

    pub fn rewind(count: usize) {
        PROFILE.with_borrow_mut(|p| {
            p.costs[*p.stack.last().unwrap()].rewound += count;
            p.previous = None;
        });
    }

    pub fn start() {
        PROFILE.with_borrow_mut(|p| p.costs[*p.stack.last().unwrap()].starts += 1);
    }

    pub fn cancel() {
        PROFILE.with_borrow_mut(|p| p.costs[*p.stack.last().unwrap()].cancels += 1);
    }

    pub fn report(label: &str, tokens: usize, details: bool) {
        PROFILE.with_borrow_mut(|p| {
            assert!(p.stack.is_empty());
            let sum = |f: fn(&Cost) -> usize| p.costs.iter().map(f).sum::<usize>();
            let rewound = sum(|c| c.rewound);
            assert_eq!(p.advances, tokens + rewound, "{label}");
            println!(
                "{label}: tokens={tokens} depth={} looks={} repeated={} starts={} cancelled={} rewound={rewound}",
                p.depth, sum(|c| c.looks), sum(|c| c.repeats), sum(|c| c.starts), sum(|c| c.cancels),
            );
            if details {
                let mut rows = RULES.iter().zip(&p.costs).collect::<Vec<_>>();
                rows.sort_by_key(|(_, c)| std::cmp::Reverse(c.repeats));
                println!("rule calls looks repeated starts cancelled rewound");
                for (i, (rule, c)) in rows.into_iter().enumerate() {
                    if i < 12 || c.rewound > 0 {
                        println!("{rule} {} {} {} {} {} {}", c.calls, c.looks, c.repeats, c.starts, c.cancels, c.rewound);
                    }
                }
            }
            p.costs.fill(Cost::default());
            p.depth = 0;
            p.advances = 0;
        });
    }
}

fn close_segment(expected: &mut String, segment: &str) {
    for tag in segment.chars() {
        expected.push(tag);
        expected.push(if tag == 'F' { 'a' } else { 'A' });
    }
    expected.push('A');
    expected.push_str(&")".repeat(segment.len()));
}

fn check_chains() {
    use syntax::SyntaxKind::*;
    use syntax::WalkEvent::{Enter, Leave};

    let mut tokens = 0;
    let mut checked = 0;
    for length in 0..=7 {
        for mut code in 0..4usize.pow(length) {
            let mut source = String::from("module M where\nx :: ");
            let mut expected = String::new();
            let mut segment = String::new();
            let mut kinds = 0;
            for _ in 0..length {
                let step = code % 4;
                code /= 4;
                source.push_str(["A -> ", "A => ", "forall a. ", "A :: "][step]);
                if step == 3 {
                    expected.push('K');
                    close_segment(&mut expected, &segment);
                    segment.clear();
                    kinds += 1;
                } else {
                    segment.push(['R', 'C', 'F'][step]);
                }
            }
            source.push_str("A\n");
            close_segment(&mut expected, &segment);
            expected.push_str(&")".repeat(kinds));
            let lexed = lexing::lex(&source);
            let layout = lexing::layout(&lexed);
            tokens += layout.len();
            let (parsed, errors) = parse(&lexed, &layout);
            assert!(errors.is_empty(), "{source}: {errors:?}");
            let mut actual = String::new();
            for event in parsed.syntax_node().preorder() {
                let (Enter(node) | Leave(node)) = &event;
                let tag = match node.kind() {
                    TypeKinded => 'K',
                    TypeArrow => 'R',
                    TypeConstrained => 'C',
                    TypeForall => 'F',
                    TypeConstructor if matches!(event, Enter(_)) => 'A',
                    TypeVariableBinding if matches!(event, Enter(_)) => 'a',
                    _ => continue,
                };
                actual.push(if matches!(event, Enter(_)) { tag } else { ')' });
            }
            assert_eq!(actual, expected, "{source}");
            checked += 1;
        }
    }
    trace::report(&format!("Checked {checked} type chains"), tokens, false);
}

fn profile(source: &str, label: &str) -> usize {
    let lexed = lexing::lex(source);
    let tokens = lexing::layout(&lexed);
    let (actual, errors) = parse(&lexed, &tokens);
    let (reference, diagnostics) = parsing::parse(&lexed, &tokens);
    let a = actual.syntax_node();
    let b = reference.syntax_node();
    assert!(a.preorder_pointers().eq(b.preorder_pointers()), "{label}");
    assert!(
        a.tokens()
            .map(|t| (t.kind(), t.text_range()))
            .eq(b.tokens().map(|t| (t.kind(), t.text_range()))),
        "{label}"
    );
    assert!(
        errors
            .iter()
            .map(|e| (e.offset, e.position, &e.message))
            .eq(diagnostics.iter().map(|e| (e.offset, e.position, &e.message))),
        "{label}"
    );
    tokens.len()
}

fn main() {
    check_chains();
    for depth in [16, 128] {
        for (name, start, open, atom, close) in [
            ("arrows", "x :: ", "A -> ", "B", ""),
            ("binders", "x ", "(Just ", "a", ")"),
            ("calls", "x = ", "f (", "1", ")"),
            ("records", "x = ", "{ a: ", "1", " }"),
            ("operators", "x = ", "(1 + ", "1", ")"),
            ("cases", "x = ", "case a of b -> ", "1", ""),
            ("types", "x :: ", "F (", "A", ")"),
            ("rows", "x :: ", "{ a :: (b :: ", "A", " | r) }"),
            ("ticks", "x = ", "(a `f` ", "b", ")"),
            ("updates", "x = ", "r { a = ", "b", " }"),
            ("guards", "x = ", "case a of b | c -> ", "d", ""),
            ("bindings", "x = ", "let b = ", "a", " in b"),
            ("where", "x = ", "a where b = ", "c", ""),
            ("do", "x = ", "do ", "a", ""),
        ] {
            let end = if name == "binders" { " = a" } else { "" };
            let source = format!(
                "module M where\n{start}{}{atom}{}{end}\n",
                open.repeat(depth),
                close.repeat(depth)
            );
            let count = profile(&source, name);
            trace::report(&format!("{name}/{depth}"), count, false);
        }
    }
    let mut count = 0;
    let mut files = 0;
    for file in std::io::stdin().lines() {
        let file = file.unwrap();
        count += profile(&std::fs::read_to_string(&file).unwrap(), &file);
        files += 1;
    }
    trace::report(&format!("{files} files"), count, true);
}
