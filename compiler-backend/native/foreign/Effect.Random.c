#include "iris.h"

#include <sys/random.h>
#include <unistd.h>

double Effect_Random__random(void) {
  static bool seeded = false;
  static uint64_t state;
  if (!seeded) {
    if (getentropy(&state, sizeof state) != 0) iris_fail("could not seed the random number generator");
    seeded = true;
  }

  state += 0x9E3779B97F4A7C15ull;
  uint64_t mixed = state;
  mixed = (mixed ^ (mixed >> 30)) * 0xBF58476D1CE4E5B9ull;
  mixed = (mixed ^ (mixed >> 27)) * 0x94D049BB133111EBull;
  mixed ^= mixed >> 31;
  return (double)(mixed >> 11) * 0x1p-53;
}
