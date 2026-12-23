module Main where

import Data.Eq (class Eq)

class Class :: Parameter Int -> Constraint
class Class a

data Parameter a = Parameter (forall (x :: Parameter Int). Class x => Int)

newtype Wrapper = Wrapper Int

instance Class a
derive newtype instance Class Wrapper

derive instance Eq (Parameter a)

newtype Left :: Right Int -> Type
newtype Left a = Left Int

data Right :: Left Int -> Type
data Right a = Right

derive newtype instance Eq (Left a)
