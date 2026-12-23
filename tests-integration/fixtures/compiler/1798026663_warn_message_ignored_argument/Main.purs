module Main where

import Prim.TypeError (class Warn, Beside, Doc, Text)

data Proxy :: Type -> Type
data Proxy a = Proxy

type Ignore :: Type -> Doc
type Ignore a = Text "deprecated"

noted :: forall a. Warn (Beside (Text "This is ") (Ignore a)) => Proxy a -> Int
noted _ = 0

inferred = noted Proxy

declared :: Int
declared = noted Proxy
