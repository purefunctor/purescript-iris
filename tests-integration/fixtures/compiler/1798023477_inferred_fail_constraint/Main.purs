module Main where

import Prim.TypeError (class Fail, Quote, Beside, Text)

forbidden :: forall a. Fail (Beside (Text "never use this at ") (Quote a)) => a -> Int
forbidden _ = 0

wrapper x = forbidden x

use :: Int
use = wrapper "text"
