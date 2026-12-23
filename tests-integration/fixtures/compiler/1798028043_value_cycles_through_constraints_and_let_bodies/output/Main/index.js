export function render(dictionary) {
  return dictionary.render;
}
function $tail_constrainedAlpha_constrainedBeta($state, $argument0) {
  while (true) {
    switch ($state) {
      // constrainedAlpha
      case 0: {
        const $currentArgument0 = $argument0;
        $argument0 = $currentArgument0;
        $state = 1;
        continue;
      }
      // constrainedBeta
      case 1: {
        const $currentArgument0$1 = $argument0;
        $argument0 = $currentArgument0$1;
        $state = 0;
        continue;
      }
    }
  }
}
export function constrainedAlpha(renderADict) {
  return $tail_constrainedAlpha_constrainedBeta(0, renderADict);
}
export function constrainedBeta(renderADict$1) {
  return $tail_constrainedAlpha_constrainedBeta(1, renderADict$1);
}
export const letBeta = (() => {
  throw new Error("Top-level value initializer cycle");
})();
export const letAlpha = (() => {
  throw new Error("Top-level value initializer cycle");
})();
