module Main where

data Dict :: Constraint -> Type
data Dict c = Dict

class Name a where
  name :: a -> Int

instance c => Name (Dict c) where
  name _ = 1

instance c => Name (Array (Dict c)) where
  name _ = 2

unsolved :: forall (c :: Constraint). Dict c -> Int
unsolved dict = name dict

otherGiven :: forall (c :: Constraint) (d :: Constraint). d => Array (Dict c) -> Dict d -> Int
otherGiven dicts _ = name dicts
