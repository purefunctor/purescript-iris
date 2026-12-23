module Main where

import Prim.TypeError (class Fail, Beside, Quote, Text)

data Proxy a = Proxy

forbidden :: forall a. Fail (Beside (Text "never use this at ") (Quote a)) => Proxy a -> Int
forbidden _ = 0

forbiddenPair :: forall a b. Fail (Beside (Quote a) (Beside (Text " and ") (Quote b))) => a -> Proxy b -> Int
forbiddenPair _ _ = 0

inferred = forbidden Proxy

declared :: Int
declared = forbidden Proxy

partlyDetermined x = forbiddenPair x Proxy
