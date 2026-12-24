module Main where

import Prelude

foreign import data Foreign :: Show Int => Type -> Type

data Data :: Show Int => Type -> Type
data Data a = Data

newtype Newtype :: Show Int => Type -> Type
newtype Newtype a = Newtype a

type Synonym :: Show Int => Type -> Type
type Synonym a = a

class Class :: Show Int => Type -> Constraint
class Class a

type Uses =
  { foreign :: Foreign Int
  , data :: Data Int
  , newtype :: Newtype Int
  , synonym :: Synonym Int
  }
