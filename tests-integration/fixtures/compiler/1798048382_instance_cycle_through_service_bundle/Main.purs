module Main where

import Iris.Effect (class Has, Environment, getService, type (&))

data A = A
data B = B

class Walk a where
  walk :: a -> Int

const :: forall a b. a -> b -> a
const a _ = a

instance Walk A => Has A services where
  getService _ = A

instance Walk A => Has B services where
  getService _ = B

need :: forall services. Has (A & B) services => Environment services -> Int
need _ = 1

with :: (forall services. Environment services -> Int) -> Int
with _ = 1

instance Walk A where
  walk = const (\_ -> 1) (with need)
