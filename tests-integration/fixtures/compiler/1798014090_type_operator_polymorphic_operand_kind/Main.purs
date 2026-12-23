module Main where

data Proxy :: forall k. k -> Type
data Proxy a = Proxy

foreign import data Arrow :: Proxy Function
foreign import data Solve :: forall (f :: Type -> Type -> Type). Proxy f -> f (forall k. k -> Type) Type

infixr 5 type Solve as %

prefixToOperator :: Solve Arrow Proxy -> Arrow % Proxy
prefixToOperator value = value

operatorToOperator :: Arrow % Proxy -> Arrow % Proxy
operatorToOperator value = value

variable :: forall (p :: forall k. k -> Type). Solve Arrow p -> Arrow % p
variable value = value

class Member :: Type -> Constraint
class Member a where
  member :: a -> Int

instance Member (Arrow % Proxy) where
  member _ = 0

viaInstance :: Solve Arrow Proxy -> Int
viaInstance value = member value
