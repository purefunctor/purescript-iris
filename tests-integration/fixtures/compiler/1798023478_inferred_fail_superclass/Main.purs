module Main where

import Prim.TypeError (class Fail, Quote, Beside, Text)

forbidden :: forall a. Fail (Beside (Text "never use this at ") (Quote a)) => a -> Int
forbidden _ = 0

class Fail (Beside (Text "never use this at ") (Quote a)) <= Never a where
  never :: a -> Int

data Pair = Pair Int Int

wrapper x = Pair (never x) (forbidden x)
