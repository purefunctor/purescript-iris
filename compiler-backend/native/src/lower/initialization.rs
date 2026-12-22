use std::rc::Rc;

use functional::tree::{Binding, ExpressionId, LocalId};
use rustc_hash::FxHashSet;

use super::Lowerer;
use super::value::{Code, Environment, EnvironmentNode, GroupScope};

pub(crate) struct GroupMember<'b> {
    pub(crate) binding: &'b Binding,
    pub(crate) computed: Vec<ExpressionId>,
}

pub(crate) struct Initialization {
    pub(crate) computed: Vec<ExpressionId>,
    pub(crate) suspended: FxHashSet<LocalId>,
}

struct Visitor<'l, 'm, 'b> {
    lowerer: &'l mut Lowerer<'m>,
    module: u32,
    group: Environment,
    members: &'b [GroupMember<'b>],
    first_cell: Option<usize>,
    has_computed: bool,
    started: FxHashSet<LocalId>,
    finished: FxHashSet<LocalId>,
    initialization: Initialization,
}

impl<'m> Lowerer<'m> {
    pub(crate) fn initialization(
        &mut self,
        scope: GroupScope,
        members: &[GroupMember<'_>],
        first_cell: Option<usize>,
    ) -> Initialization {
        let mut visitor = Visitor {
            lowerer: self,
            module: scope.group.code.module,
            group: Rc::new(EnvironmentNode::Group(scope)),
            members,
            first_cell,
            has_computed: members.iter().any(|member| !member.computed.is_empty()),
            started: FxHashSet::default(),
            finished: FxHashSet::default(),
            initialization: Initialization {
                computed: Vec::new(),
                suspended: FxHashSet::default(),
            },
        };

        let mut ordered = members.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|member| member.binding.source_order);
        for member in ordered {
            visitor.visit(member);
        }
        visitor.initialization
    }
}

impl Visitor<'_, '_, '_> {
    fn visit(&mut self, member: &GroupMember<'_>) {
        let GroupMember { binding, computed } = member;
        let local = binding.parameter.id;
        if !self.started.insert(local) {
            return;
        }

        if self.initialize(binding, computed) {
            self.finished.insert(local);
        } else {
            self.initialization.suspended.insert(local);
        }
    }

    fn initialize(&mut self, binding: &Binding, computed: &[ExpressionId]) -> bool {
        let follows_cell = self.first_cell.is_some_and(|cell| binding.source_order > cell);
        if follows_cell && !computed.is_empty() {
            return false;
        }

        let code = Code { module: self.module, expression: binding.expression };
        let leaf_fuel = self.lowerer.member_fuel(code);
        let mut fuel = leaf_fuel;
        if self.lowerer.member(code, &self.group, &mut fuel).is_none() {
            return false;
        }
        if !self.has_computed {
            return true;
        }

        for expression in self.lowerer.member_leaves(code) {
            if computed.contains(&expression) {
                self.initialization.computed.push(expression);
                continue;
            }

            let leaf = Code { module: self.module, expression };
            for accessed in self.lowerer.leaf_accesses(leaf, &self.group, leaf_fuel) {
                let mut members = self.members.iter();
                let member = members.find(|member| {
                    let expression = member.binding.expression;
                    accessed == Code { module: self.module, expression }
                });
                let Some(member) = member else {
                    continue;
                };

                self.visit(member);
                if !self.finished.contains(&member.binding.parameter.id) {
                    return false;
                }
            }
        }
        true
    }
}
