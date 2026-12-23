module Main where

foreign import data W :: forall (f :: Type -> Type -> Type). f Type (f Type Type)

infixr 5 type W as %

class C :: Type -> Type -> Constraint
class C a b

instance C (a % b) b
