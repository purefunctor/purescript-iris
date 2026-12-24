module Main where

class Class :: Type -> Constraint
class Class a

data Apply (a :: Class Int => Type) (b :: Type) = Apply

infixr 6 type Apply as :*:

type Prefix = Apply Int String

type Operator = Int :*: String
