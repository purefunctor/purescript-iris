module Main where

import Iris.Effect (class Has, getService, type (&))

newtype Tag a = Tag a
newtype Clock = Clock Int

read :: forall @a @b r. Has (Tag a & Tag b & Clock) r => Record r -> { tag :: Tag b, clock :: Clock }
read env = { tag: getService env, clock: getService env }

reordered :: forall r. Has (Clock & Tag Int) r => Record r -> { tag :: Tag Int, clock :: Clock }
reordered env = read @Int @Int env

result = reordered { tag: Tag 7, clock: Clock 31 }
