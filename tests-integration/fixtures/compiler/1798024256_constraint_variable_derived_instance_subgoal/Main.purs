module Main where

import Data.Eq (class Eq, eq)
import Data.Ord (class Ord, compare)

data Proxy :: Type -> Type
data Proxy a = Proxy

data Dict :: Constraint -> Type
data Dict c = Dict (c => Int)

class Value a where
  value :: a

instance Value Int where
  value = 42

make :: forall (c :: Constraint). Proxy (c => Int) -> (c => Int) -> Dict c
make _ inner = Dict inner

instance c => Eq (Dict c) where
  eq (Dict left) (Dict right) = eq (left :: Int) (right :: Int)

instance c => Ord (Dict c) where
  compare (Dict left) (Dict right) = compare (left :: Int) (right :: Int)

data Tagged :: Constraint -> Type
data Tagged c = Tagged (Dict c)

derive instance c => Eq (Tagged c)
derive instance c => Ord (Tagged c)

newtype Wrapped :: Constraint -> Type
newtype Wrapped c = Wrapped (Dict c)

derive newtype instance c => Eq (Wrapped c)

eqFromOrd :: forall a. Ord a => a -> a -> Boolean
eqFromOrd left right = eq left right

dict = make (Proxy :: Proxy (Value Int => Int)) value

fromDerived :: Boolean
fromDerived = eq (Tagged dict) (Tagged dict)

fromSuperclass :: Boolean
fromSuperclass = eqFromOrd (Tagged dict) (Tagged dict)

fromNewtype :: Boolean
fromNewtype = eq (Wrapped dict) (Wrapped dict)
