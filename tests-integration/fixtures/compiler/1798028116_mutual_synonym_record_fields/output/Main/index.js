export const Leaf = "Leaf";
export const Tree = ($value0) => ({
  tag: "Tree",
  _1: $value0
});
export function build(child) {
  return (value) => {
    return {
      tag: "Tree",
      _1: {
        child,
        value
      }
    };
  };
}
export function match(tree) {
  if (tree.tag === "Tree") {
    const { _1: fields } = tree;
    return fields.child;
  }
  if (tree === "Leaf") {
    return "Leaf";
  }
  throw new Error("Pattern match failure");
}
export function annotated(tree) {
  return build(match(tree))(1 | 0);
}
