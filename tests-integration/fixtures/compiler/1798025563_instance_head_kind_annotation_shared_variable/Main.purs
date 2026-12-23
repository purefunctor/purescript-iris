module Main where

data Tagged :: Type -> Type
data Tagged a = Tagged

foreign import data Tag :: forall t. t -> Tagged t

class Example :: forall t. Tagged t -> Constraint
class Example a

instance Example ((Tag ((x) :: t)) :: Tagged t)
