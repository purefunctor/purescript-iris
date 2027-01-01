export function select(test) {
  return (yes) => {
    return (no) => {
      return (input) => {
        {
          const value = input;
          if (test(value)) {
            return yes(value);
          }
        }
        return no(input);
      };
    };
  };
}
