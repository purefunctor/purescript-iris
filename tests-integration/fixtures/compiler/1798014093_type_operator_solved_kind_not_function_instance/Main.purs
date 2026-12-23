module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Pair :: Type -> Type -> Type
foreign import data PairProxy :: Proxy Pair
foreign import data Solve :: forall (f :: Type -> Type -> Type). Proxy f -> f Type Type

infixr 5 type Solve as %

class Consume :: Type -> Type -> Constraint
class Consume a b

instance Consume (PairProxy % b) b
