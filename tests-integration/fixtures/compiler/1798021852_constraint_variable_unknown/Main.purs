module Main where

import Prim.Row (class Cons)

data Box :: Type -> Type
data Box a = Box

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

need :: forall (c :: Constraint). c => Box (c => Int) -> Int
need _ = 0

unknownBeforeSolving :: Int
unknownBeforeSolving = need (Box :: Box (Missing => Int))

needField :: forall r t (c :: Constraint). Cons "x" (Box (c => Int)) t r => c => Proxy r -> Int
needField _ = 0

unknownWhileSolving :: Int
unknownWhileSolving = needField (Proxy :: Proxy (x :: Missing))
