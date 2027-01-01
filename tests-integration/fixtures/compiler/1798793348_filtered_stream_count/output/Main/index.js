import * as $runtime from "../runtime.js";
import * as Control_Category from "../Control.Category/index.js";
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
    return count(select(keep)({
      tag: "Stream",
      _1: (i) => (done) => ($yield) => i === limit ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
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
  return count(select(keep)({
    tag: "Stream",
    _1: (i) => (done) => ($yield) => i === (table.length * (5e4 | 0) | 0) ? done(Data_Unit.unit) : $yield(i + (1 | 0) | 0)
  }));
}
export function search(read) {
  return first({
    tag: "Stream",
    _1: (start) => {
      return (done) => {
        return ($yield) => {
          const seek = (i) => {
            let $argument0 = i;
            while (true) {
              const $currentArgument0 = $argument0;
              if ($currentArgument0 === (table.length * (5e4 | 0) | 0)) {
                return done(Data_Unit.unit);
              } else {
                const next = $currentArgument0 + (1 | 0) | 0;
                if (read(next) > (1 | 0)) {
                  return $yield(next);
                } else {
                  $argument0 = next;
                  continue;
                }
              }
            }
          };
          return seek(start);
        };
      };
    }
  });
}
export function skip(read) {
  return first({
    tag: "Stream",
    _1: (start) => {
      return (done) => {
        return ($yield) => {
          const seek = (i) => {
            let $argument0 = i;
            while (true) {
              const $currentArgument0 = $argument0;
              if (Data_Tuple.fst({
                tag: "Tuple",
                _1: $currentArgument0 === (1e5 | 0),
                _2: $currentArgument0
              })) {
                return done(Data_Unit.unit);
              } else {
                const next = $currentArgument0 + (1 | 0) | 0;
                if (read(next) > (1 | 0)) {
                  return $yield(next);
                } else {
                  $argument0 = next;
                  continue;
                }
              }
            }
          };
          return seek(start);
        };
      };
    }
  });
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
