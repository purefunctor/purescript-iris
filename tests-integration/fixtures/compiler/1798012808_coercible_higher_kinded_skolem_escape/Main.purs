module Main where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

data Proxy a = Proxy

data Shared a = Shared a

type role Shared nominal

newtype Constant x a = Constant (Shared (x -> x))

newtype Varying a = Varying (Shared (a -> a))

newtype Integer a = Integer (Shared (Int -> Int))

data Holder :: (Type -> Type) -> Type
data Holder f = Holder (f Int) (f String)

make :: forall x. Proxy x -> Holder (Constant x)
make _ = Holder (Constant (Shared \x -> x)) (Constant (Shared \x -> x))

escaping = \proxy -> (coerce (make proxy) :: Holder Varying)

solvable = \proxy -> (coerce (make proxy) :: Holder Integer)

constrained :: forall x z. Coercible (Holder (Constant x)) (Holder Varying) => z -> Int
constrained _ = 0

consume :: (forall z. z -> Int) -> Int -> Int
consume f n = f n

escapingInfix :: Int
escapingInfix = constrained `consume` 0
