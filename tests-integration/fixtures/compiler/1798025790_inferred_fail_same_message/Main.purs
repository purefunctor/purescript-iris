module Main where

import Prim.TypeError (class Fail, Beside, Quote, Text)

forbidden ::
  forall a.
  Fail (Beside (Quote a) (Text " is forbidden")) =>
  Fail (Beside (Quote a) (Beside (Text " is ") (Text "forbidden"))) =>
  a ->
  Int
forbidden _ = 0

wrapper x = forbidden x
