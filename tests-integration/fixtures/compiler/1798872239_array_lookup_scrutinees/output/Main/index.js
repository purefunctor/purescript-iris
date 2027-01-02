import "../Data.Array/index.js";
export function pick(xs) {
  return (i) => {
    const $has = !(0 >= xs.length);
    const $item = $has && xs[0];
    const $has$1 = !(i < 0 || i >= xs.length);
    const $item$1 = $has$1 && xs[i];
    const $last = xs.length - 1 | 0;
    const $has$2 = !($last < 0 || $last >= xs.length);
    const $item$2 = $has$2 && xs[$last];
    if ($has && $item === (1 | 0) && $has$1 && $has$2) {
      if ($item$1 > $item$2) {
        return $item$1;
      }
    }
    if ($has && $has$1 && $has$2) {
      return ($item + $item$1 | 0) - $item$2 | 0;
    }
    if ($has && !$has$1 && $has$2) {
      return $item - $item$2 | 0;
    }
    if (!$has && !$has$1 && !$has$2) {
      return 0 | 0;
    }
    return 42 | 0;
  };
}
