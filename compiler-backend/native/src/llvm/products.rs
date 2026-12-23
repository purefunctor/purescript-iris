use rustc_hash::FxHashMap;

use crate::ir::{
    Block, Function, FunctionId, FunctionKind, Instruction, Program, Terminator, Type, Value,
    Variable,
};
use crate::ownership::{instruction_uses, terminator_uses};

#[derive(Clone, Copy)]
pub(super) struct Product {
    pub result: Variable,
    pub tag: u32,
    callee: FunctionId,
}

#[derive(Default)]
pub(super) struct Products {
    pub returns_product: bool,
    pub objects: FxHashMap<Variable, Product>,
}

pub(super) fn analyze(program: &Program) -> Vec<Products> {
    let ids = (0..).map(FunctionId);
    let functions = ids.clone().zip(&program.functions);
    let candidates = functions.filter_map(|(id, function)| Some((id, product_tag(function)?)));
    let mut tags = candidates.collect::<FxHashMap<_, _>>();

    let mut functions = Vec::with_capacity(program.functions.len());
    for function in &program.functions {
        let mut products = Products::default();

        for block in &function.blocks {
            if let Terminator::TailCall { function, .. } = block.terminator {
                tags.remove(&function);
            }

            let mut instructions = block
                .instructions
                .iter()
                .filter(|instruction| !matches!(instruction, Instruction::Drop { .. }))
                .peekable();

            while let Some(instruction) = instructions.next() {
                let Instruction::Let { target, value } = instruction else { continue };
                let Value::Call { function: callee, .. } = value else { continue };
                let Some(&tag) = tags.get(callee) else { continue };

                let next = instructions.peek().copied();
                if let Some(Instruction::Let { target: object, value }) = next
                    && let Value::Convert { value: source } = value
                    && source == target
                    && function.variable_type(*object) == Type::Heap
                {
                    let product = Product { result: *target, tag, callee: *callee };
                    products.objects.insert(*target, product);
                    products.objects.insert(*object, product);
                } else {
                    tags.remove(callee);
                }
            }
        }

        if !products.objects.is_empty() {
            products.reject_escapes(program, function, &mut tags);
        }
        functions.push(products);
    }

    for (id, products) in ids.zip(&mut functions) {
        products.returns_product = tags.contains_key(&id);
        products.objects.retain(|_, product| tags.contains_key(&product.callee));
    }

    functions
}

impl Products {
    fn reject_escapes(
        &self,
        program: &Program,
        function: &Function,
        tags: &mut FxHashMap<FunctionId, u32>,
    ) {
        let mut reject = |variable| {
            if let Some(product) = self.objects.get(&variable) {
                tags.remove(&product.callee);
            }
        };

        for block in &function.blocks {
            for instruction in &block.instructions {
                match instruction {
                    Instruction::Let { target, value: Value::Convert { .. } }
                        if self.objects.contains_key(target) =>
                    {
                        continue;
                    }
                    Instruction::Let {
                        value: Value::Field { fields: 2, index: 0..=1, .. } | Value::Tag { .. },
                        ..
                    }
                    | Instruction::Drop { .. }
                    | Instruction::Unpack { fields: 2, token: None, .. } => continue,
                    _ => {}
                }

                for (variable, _) in instruction_uses(program, instruction) {
                    reject(variable);
                }
            }

            for (variable, _) in terminator_uses(program, &block.terminator) {
                reject(variable);
            }
        }
    }
}

fn product_tag(function: &Function) -> Option<u32> {
    if function.kind != FunctionKind::Worker || function.result != Type::Uniform {
        return None;
    }

    let mut tag = None;
    for block in &function.blocks {
        match block.terminator {
            Terminator::Return { .. } => {
                let current = returned_product(block)?.tag;
                if tag.is_some_and(|previous| previous != current) {
                    return None;
                }
                tag = Some(current);
            }
            Terminator::TailCall { .. } | Terminator::TailApply { .. } => return None,
            _ => {}
        }
    }

    tag
}

pub(super) struct ProductReturn<'a> {
    pub prefix: &'a [Instruction],
    pub fields: [Variable; 2],
    pub token: Option<Variable>,
    tag: u32,
}

pub(super) fn returned_product(block: &Block) -> Option<ProductReturn<'_>> {
    let Terminator::Return { value: result } = block.terminator else { return None };

    let [
        prefix @ ..,
        Instruction::Let { target: object, value: Value::Construct { tag, fields, token } },
        Instruction::Let { target, value: Value::Convert { value } },
    ] = block.instructions.as_slice()
    else {
        return None;
    };

    if *target != result || object != value {
        return None;
    }

    let fields = fields.as_slice().try_into().ok()?;
    Some(ProductReturn { prefix, fields, token: *token, tag: *tag })
}
