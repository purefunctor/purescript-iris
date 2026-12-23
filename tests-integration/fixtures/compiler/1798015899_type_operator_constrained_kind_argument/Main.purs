module Main where

class Class :: Type -> Constraint
class Class a

foreign import data Apply :: (Class Int => Type) -> Type -> Type

infixr 6 type Apply as :*:

type Prefix = Apply Int String

type Operator = Int :*: String
