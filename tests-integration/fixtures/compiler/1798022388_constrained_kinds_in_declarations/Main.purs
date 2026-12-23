module Main where

import Prelude

foreign import data Fields :: Show Int => Row Type

type RecordTail = { | Fields }

data Parameter :: (Show Int => Type) -> Type
data Parameter (a :: Type) = Parameter a

class Nullary :: Show Int => Constraint
class Nullary

instance Nullary

foreign import data Field :: Show Int => Type

newtype Derived = Derived Field

derive newtype instance Show Derived
