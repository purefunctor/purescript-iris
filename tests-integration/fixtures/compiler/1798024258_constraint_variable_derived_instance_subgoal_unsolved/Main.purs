module Main where

import Data.Eq (class Eq, eq)
import Data.Ord (class Ord, compare)

data Dict :: Constraint -> Type
data Dict c = Dict Int

instance c => Eq (Dict c) where
  eq (Dict a) (Dict b) = eq a b

data Field :: Constraint -> Type
data Field c = Field (Dict c)

derive instance Eq (Field c)

newtype Wrap :: Constraint -> Type
newtype Wrap c = Wrap (Dict c)

derive newtype instance Eq (Wrap c)

data Tagged :: Constraint -> Type
data Tagged c = Tagged Int

derive instance c => Eq (Tagged c)
derive instance Ord (Tagged c)
