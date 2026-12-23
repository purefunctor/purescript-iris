module Main where

import Prim.TypeError (class Fail, Beside, Quote, Text)

data Proxy a = Proxy

forbidden :: forall a. Fail (Beside (Text "never use this at ") (Quote a)) => Proxy a -> Int
forbidden _ = 0

forbiddenTwice ::
  forall a.
  Fail (Beside (Quote a) (Text " is forbidden")) =>
  Fail (Beside (Quote a) (Beside (Text " is ") (Text "forbidden"))) =>
  Proxy a ->
  Int
forbiddenTwice _ = 0

class Size a where
  size :: a -> Int
  other :: a -> Int

instance Size Int where
  size _ = forbidden Proxy
  other _ = forbiddenTwice Proxy
