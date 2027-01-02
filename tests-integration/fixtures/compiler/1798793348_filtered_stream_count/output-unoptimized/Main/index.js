import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
import * as Data_Boolean from "../Data.Boolean/index.js";
import * as Data_Tuple from "../Data.Tuple/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
const Stream = ($value0) => ({
  tag: "Stream",
  _1: $value0
});
function select(keep) {
  return ($stream) => {
    if ($stream.tag === "Stream") {
      const { _1: step } = $stream;
      return {
        tag: "Stream",
        _1: (start) => {
          return (done) => {
            return ($yield) => {
              const seek = (i) => {
                return step(i)(done)((next) => keep(next) ? $yield(next) : seek(next));
              };
              return seek(start);
            };
          };
        }
      };
    } else {
      throw $runtime.patternFailure();
    }
  };
}
function count($stream) {
  if ($stream.tag === "Stream") {
    const { _1: step } = $stream;
    const loop = (i) => {
      return (n) => {
        return step(i)(($unit) => n)((next) => loop(next)(n + (1 | 0) | 0));
      };
    };
    return loop(0 | 0)(0 | 0);
  } else {
    throw $runtime.patternFailure();
  }
}
export function countWhere(keep) {
  return (limit) => {
    const step = (i) => {
      return (done) => {
        return ($yield) => {
          if (i === limit) {
            return done(Data_Unit.unit);
          } else {
            return $yield(i + (1 | 0) | 0);
          }
        };
      };
    };
    return count(select(keep)({
      tag: "Stream",
      _1: step
    }));
  };
}
function first($stream) {
  if ($stream.tag === "Stream") {
    const { _1: step } = $stream;
    return step(0 | 0)(($unit) => -1 | 0)(Control_Category.identity(Control_Category.categoryFn));
  } else {
    throw $runtime.patternFailure();
  }
}
function opaque(x) {
  return x + (1 | 0) | 0;
}
export function countTable(keep) {
  const step = (i) => {
    return (done) => {
      return ($yield) => {
        if (i === /* @__PURE__ */ Math.imul(table.length, 5e4 | 0)) {
          return done(Data_Unit.unit);
        } else {
          return $yield(i + (1 | 0) | 0);
        }
      };
    };
  };
  return count(select(keep)({
    tag: "Stream",
    _1: step
  }));
}
export function search(read) {
  const step = (i) => {
    return (done) => {
      return ($yield) => {
        if (i === /* @__PURE__ */ Math.imul(table.length, 5e4 | 0)) {
          return done(Data_Unit.unit);
        } else {
          return $yield(i + (1 | 0) | 0);
        }
      };
    };
  };
  return first(select((i$1) => read(i$1) > (1 | 0))({
    tag: "Stream",
    _1: step
  }));
}
export function skip(read) {
  const step = (i) => {
    return (done) => {
      return ($yield) => {
        if (Data_Tuple.fst({
          tag: "Tuple",
          _1: i === config.limit,
          _2: i
        })) {
          return done(Data_Unit.unit);
        } else {
          return $yield(i + (1 | 0) | 0);
        }
      };
    };
  };
  return first(select((i$1) => read(i$1) > (1 | 0))({
    tag: "Stream",
    _1: step
  }));
}
export function countWith(predicate) {
  return (limit) => {
    let $result$1;
    $guard: {
      if (predicate.tag === "Just") {
        const { _1: f } = predicate;
        $result$1 = f;
        break $guard;
      }
      if (Data_Boolean.otherwise) {
        $result$1 = ($int) => true;
        break $guard;
      }
      throw $runtime.patternFailure();
    }
    const keep = $result$1;
    const $result = keep;
    return count(select($result)({
      tag: "Stream",
      _1: (i) => (done) => ($yield) => i >= limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
    }));
  };
}
const table = [opaque(2 | 0), 3 | 0];
const config = {
  seed: {
    tag: "Tuple",
    _1: 1 | 0,
    _2: 2 | 0
  },
  limit: 1e5 | 0
};
