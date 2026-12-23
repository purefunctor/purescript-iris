module Main where

import Prim.Coerce (class Coercible)
import Safe.Coerce (coerce)

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

type role Proxy nominal

foreign import data Any :: forall k. k

foreign import data Holder :: (forall k. Type -> Type) -> Type

type role Holder representational

newtype Constant :: forall j. j -> (forall k. Type -> Type)
newtype Constant p a = Constant (Proxy (Any :: j))

newtype Varying :: forall (k :: Type). Type -> Type
newtype Varying a = Varying (Proxy (Any :: k))

newtype Same :: forall j. j -> (forall k. Type -> Type)
newtype Same p a = Same (Proxy (Any :: j))

foreign import make :: forall j (p :: j). Proxy p -> Holder (Constant p)

escaping = \proxy -> (coerce (make proxy) :: Holder Varying)

solvable = \proxy -> (coerce (make proxy) :: Holder (Same Int))

constrained :: forall j (p :: j) z. Coercible (Holder (Constant p)) (Holder Varying) => z -> Int
constrained _ = 0

consume :: (forall z. z -> Int) -> Int -> Int
consume f n = f n

escapingInfix :: Int
escapingInfix = constrained `consume` 0
