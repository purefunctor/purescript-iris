module Main where

type K r = forall k. k -> r

foreign import data Tag :: Type -> Type

foreign import data Tagged :: forall j. j -> K (Tag j)

data Matches :: forall j. j -> Tag j -> Type
data Matches a tag = Matches

data Data :: K Type
data Data a = Data (Matches a (Tagged a Int))

type Synonym :: K Type
type Synonym a = Matches a (Tagged a Int)

class Class :: K Constraint
class Class a where
  member :: Matches a (Tagged a Int)

data Mismatched :: K Type
data Mismatched a = Mismatched (Matches 1 (Tagged a 2))
