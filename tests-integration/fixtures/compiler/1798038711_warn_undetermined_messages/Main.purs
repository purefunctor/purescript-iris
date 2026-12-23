module Main where

import Prim.TypeError (class Warn, Beside, Doc, Text)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

message :: forall (message :: Doc). Warn message => Proxy message -> Int
message _ = 0

unknownMessage = message Proxy

rigidMessage :: forall (message :: Doc). Proxy message -> Int
rigidMessage proxy = message proxy

inferredRigidMessage = (\proxy -> message proxy) :: forall (message :: Doc). Proxy message -> Int

symbol :: forall (symbol :: Symbol). Warn (Beside (Text "symbol ") (Text symbol)) => Proxy symbol -> Int
symbol _ = 0

unknownSymbol = symbol Proxy
