module Main where

data K :: Type -> Type
data K a = K

data Dict :: Constraint -> Type
data Dict c = Dict

class Num a where
  num :: K a -> Int

need :: forall (e :: Constraint). e => K (e => Int) -> Int
need _ = 0

class Name a where
  name :: forall (e :: Constraint) b. Num b => a -> K b -> K (e => Int) -> Int

instance c => Name (Dict c) where
  name :: forall (e :: Constraint) b. c => Num b => Dict c -> K b -> K (e => Int) -> Int
  name _ _ k = need k
