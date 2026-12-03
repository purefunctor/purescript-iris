use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use itertools::Itertools;
use parking_lot::Mutex;
use petgraph::algo::kosaraju_scc;
use petgraph::graph::{DiGraph, NodeIndex};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TaskId(usize);

impl TaskId {
    pub fn index(self) -> usize {
        let TaskId(index) = self;
        index
    }
}

#[derive(Debug, Default)]
pub struct TaskGraph {
    costs: Vec<u64>,
    continuations: Vec<Option<TaskId>>,
    dependencies: Vec<(TaskId, TaskId)>,
}

impl TaskGraph {
    pub fn add_task(&mut self, cost: u64) -> TaskId {
        let id = TaskId(self.costs.len());
        self.costs.push(cost);
        self.continuations.push(None);
        id
    }

    pub fn add_continuation(&mut self, task: TaskId, continuation: TaskId) {
        let TaskId(index) = task;
        self.continuations[index] = Some(continuation);
        self.add_dependency(continuation, task);
    }

    pub fn add_dependency(&mut self, task: TaskId, dependency: TaskId) {
        self.dependencies.push((task, dependency));
    }
}

#[derive(Clone, Copy)]
struct ComponentId(usize);

struct Schedule<'a> {
    continuations: &'a [Option<TaskId>],
    components: Vec<Vec<TaskId>>,
    dependents: Vec<Vec<ComponentId>>,
    dependency_counts: Vec<usize>,
    priorities: Vec<u64>,
}

impl<'a> Schedule<'a> {
    fn new(graph: &'a TaskGraph) -> Schedule<'a> {
        type DependencyGraph = DiGraph<(), ()>;

        let task_count = graph.costs.len();
        let dependency_count = graph.dependencies.len();
        let mut dependency_graph = DependencyGraph::with_capacity(task_count, dependency_count);
        for _ in 0..task_count {
            dependency_graph.add_node(());
        }
        for &(TaskId(task), TaskId(dependency)) in &graph.dependencies {
            dependency_graph.add_edge(NodeIndex::new(task), NodeIndex::new(dependency), ());
        }

        let components = kosaraju_scc(&dependency_graph);
        let mut component_of = vec![0; task_count];
        for (component, tasks) in components.iter().enumerate() {
            for task in tasks {
                component_of[task.index()] = component;
            }
        }

        let mut dependents = vec![Vec::new(); task_count];
        let mut dependency_counts = vec![0; components.len()];
        for &(TaskId(task), TaskId(dependency)) in &graph.dependencies {
            let component = component_of[task];
            if component != component_of[dependency] {
                dependents[dependency].push(ComponentId(component));
                dependency_counts[component] += 1;
            }
        }

        let mut priorities = vec![0; task_count];
        let mut component_priorities = vec![0; components.len()];
        for (component, tasks) in components.iter().enumerate().rev() {
            for task in tasks {
                let task = task.index();
                let downstream = dependents[task].iter();
                let downstream = downstream.map(|&ComponentId(index)| component_priorities[index]);
                let downstream = downstream.max().unwrap_or(0);
                priorities[task] = graph.costs[task].saturating_add(downstream);
            }
            let component_priority = tasks.iter().map(|task| priorities[task.index()]).max();
            component_priorities[component] = component_priority.unwrap_or(0);
        }

        let components = components.into_iter().map(|tasks| {
            let tasks = tasks.into_iter().map(|task| TaskId(task.index()));
            tasks.collect_vec()
        });
        let components = components.collect_vec();

        Schedule {
            continuations: &graph.continuations,
            components,
            dependents,
            dependency_counts,
            priorities,
        }
    }
}

struct Runner<'a, E, F> {
    schedule: &'a Schedule<'a>,
    remaining_dependencies: Vec<AtomicUsize>,
    ready: Mutex<BinaryHeap<(u64, Reverse<TaskId>)>>,
    execute: &'a F,
    failed: AtomicBool,
    error: Mutex<Option<E>>,
}

impl<'a, E, F, Run> Runner<'a, E, F>
where
    E: Send,
    F: Fn() -> Run + Sync,
    Run: FnMut(TaskId) -> Result<(), E>,
{
    fn release<'scope>(&'scope self, scope: &rayon::Scope<'scope>, tasks: &[TaskId]) {
        if tasks.is_empty() {
            return;
        }
        {
            let mut ready = self.ready.lock();
            for &task in tasks {
                let TaskId(index) = task;
                ready.push((self.schedule.priorities[index], Reverse(task)));
            }
        }
        for _ in tasks {
            scope.spawn(move |scope| self.execute_next(scope));
        }
    }

    fn execute_next<'scope>(&'scope self, scope: &rayon::Scope<'scope>) {
        let next = self.ready.lock().pop();
        let (_, Reverse(task)) = next.expect("invariant violated: a released task is not ready");
        let mut execute = (self.execute)();
        let mut next = Some(task);
        while let Some(task) = next {
            if self.failed.load(Ordering::Acquire) {
                return;
            }
            if let Err(task_error) = execute(task) {
                self.failed.store(true, Ordering::Release);
                let mut error = self.error.lock();
                error.get_or_insert(task_error);
                return;
            }
            let TaskId(index) = task;
            let dependents = self.schedule.dependents[index].iter();
            let released = dependents.filter(|&&ComponentId(dependent)| {
                self.remaining_dependencies[dependent].fetch_sub(1, Ordering::AcqRel) == 1
            });
            let released = released.flat_map(|&ComponentId(dependent)| {
                let component = &self.schedule.components[dependent];
                component.iter().copied()
            });
            let mut released = released.collect_vec();
            next = self.schedule.continuations[index].filter(|next| released.contains(next));
            released.retain(|released| Some(*released) != next);
            self.release(scope, &released);
        }
    }
}

pub fn execute_prioritized<E, F, Run>(graph: &TaskGraph, execute: &F) -> Result<(), E>
where
    E: Send,
    F: Fn() -> Run + Sync,
    Run: FnMut(TaskId) -> Result<(), E>,
{
    let schedule = Schedule::new(graph);
    let remaining_dependencies = schedule.dependency_counts.iter().copied().map(AtomicUsize::new);
    let remaining_dependencies = remaining_dependencies.collect_vec();
    let initial = schedule
        .dependency_counts
        .iter()
        .positions(|dependency_count| *dependency_count == 0)
        .flat_map(|component| &schedule.components[component]);
    let initial = initial.copied().collect_vec();
    let runner = Runner {
        schedule: &schedule,
        remaining_dependencies,
        ready: Mutex::new(BinaryHeap::new()),
        execute,
        failed: AtomicBool::new(false),
        error: Mutex::new(None),
    };

    rayon::scope(|scope| runner.release(scope, &initial));

    runner.error.into_inner().map_or(Ok(()), Err)
}
