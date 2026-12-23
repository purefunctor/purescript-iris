module Main where

import Prim.Coerce (class Coercible)

newtype N = N N

data P :: Type -> Type -> Type
data P a b = P

need :: forall a b. Coercible a b => P a b -> Int
need _ = 0

test :: Int
test = need (P :: P N Int)
