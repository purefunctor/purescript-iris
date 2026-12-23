module Main where

data Dict :: Constraint -> Type
data Dict c = Dict (c => Int)

class Name a where
  name :: a -> Int

instance c => Name (Dict c) where
  name (Dict inner) = inner
