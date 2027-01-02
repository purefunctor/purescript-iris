export function fields(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      const run = row.run;
      return run(value);
    };
  };
}
export function whole(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const record = $scrutinee;
      const run = row.run;
      return run(record.n);
    };
  };
}
export function otherInput(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = n;
      const run = row.run;
      return run(value);
    };
  };
}
export function computed(n) {
  return (test) => {
    return (row) => {
      const $scrutinee = { n };
      const $scrutinee$1 = test(n);
      if ($scrutinee.n === (0 | 0)) {
        const flag = $scrutinee$1;
        if (flag) {
          if (flag) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      return row.run(value);
    };
  };
}
export function erased(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = n;
      return row.run(value);
    };
  };
}
export function guarded(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      const run = row.run;
      return run(value);
    };
  };
}
export function section(n) {
  return (active) => {
    return (row) => {
      return ((section410) => {
        const $scrutinee = { n };
        if ($scrutinee.n === (0 | 0)) {
          if (active) {
            if (active) {
              return 1 | 0;
            }
          }
        }
        const value = section410;
        const run = row.run;
        return run(value);
      })(7 | 0);
    };
  };
}
export function discard(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      const run = row.run;
      return run(value);
    };
  };
}
export function accessor(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      const $scrutinee$1 = (section526) => section526.n;
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const value = $scrutinee.n;
      return row.run(value);
    };
  };
}
export function wildcard(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      const run = row.run;
      return run(7 | 0);
    };
  };
}
export function fallback(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      {
        const record = $scrutinee;
        if (true) {
          return row.run(7 | 0);
        }
      }
      return 1e3 | 0;
    };
  };
}
export function computedGuard(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      {
        const record = $scrutinee;
        if (true) {
          return row.run(record.n);
        }
      }
      return 1e3 | 0;
    };
  };
}
export function nestedArgument(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      {
        const record = $scrutinee;
        if (true) {
          const run = row.run;
          return run(record.n);
        }
      }
      return 1e3 | 0;
    };
  };
}
export function computedTest(row) {
  return row.run(7 | 0);
}
export function combinedTest(row) {
  const run = row.run;
  return run(7 | 0);
}
export function selected(row) {
  return row.run(7 | 0);
}
export function selectedLater(n) {
  return (active) => {
    return (row) => {
      const $scrutinee = { n };
      if ($scrutinee.n === (0 | 0)) {
        if (active) {
          if (active) {
            return 1 | 0;
          }
        }
      }
      {
        const record = $scrutinee;
        if (true) {
          const run = row.run;
          return run(record.n);
        }
      }
      return 1e3 | 0;
    };
  };
}
export function twoTests(n) {
  return (row) => {
    {
      if (true) {
        if (true) {
          const run = row.run;
          return run(7 | 0);
        }
      }
    }
    return 98 | 0;
  };
}
