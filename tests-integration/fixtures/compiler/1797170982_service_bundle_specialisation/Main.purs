module Main where

import Iris.Effect (class Has, Environment, getService, type (&))
import Iris.Effect.Environment ((&))

newtype Tag a = Tag a
newtype Clock = Clock Int

read :: forall @a @b r. Has (Tag a & Tag b & Clock) r => Environment r -> { tag :: Tag b, clock :: Clock }
read env = { tag: getService env, clock: getService env }

reordered :: forall r. Has (Clock & Tag Int) r => Environment r -> { tag :: Tag Int, clock :: Clock }
reordered env = read @Int @Int env

result = reordered (Tag 7 & Clock 31)
