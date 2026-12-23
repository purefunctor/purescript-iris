module Main where

import Prim.Coerce (class Coercible)

newtype N = N Int

check :: forall a b. Coercible a b => a -> b -> Int
check _ _ = 0

data A :: Type -> Type
data A a = A (B a) (forall (x :: Syn Int). F x)
data B :: Type -> Type
data B a = B a (Syn a)
type Syn a = A a
foreign import data F :: Syn Int -> Type

test :: A Int -> A N -> Int
test x y = check x y
