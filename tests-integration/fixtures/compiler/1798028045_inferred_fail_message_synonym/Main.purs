module Main where

import Prim.TypeError (class Fail, Doc, Text)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type Same :: Doc -> Doc
type Same a = a

forbidden :: forall (message :: Doc). Fail (Same message) => Proxy message -> Int
forbidden _ = 0

wrapper x = forbidden x

use :: Int
use = wrapper (Proxy :: Proxy (Text "chosen by the caller"))
