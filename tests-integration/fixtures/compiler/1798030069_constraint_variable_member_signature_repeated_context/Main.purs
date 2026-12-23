module Main where

data K :: Type -> Type
data K a = K

class Num a where
  num :: K a -> Int

instance Num Int where
  num _ = 1

data Dict :: Constraint -> Type
data Dict c = Dict (c => Int)

make :: forall (c :: Constraint). K (c => Int) -> (c => Int) -> Dict c
make _ x = Dict x

class Name a where
  name :: a -> Int

instance c => Name (Dict c) where
  name :: c => Dict c -> Int
  name (Dict x) = x

test :: Int
test = name (make (K :: K (Num Int => Int)) (num (K :: K Int)))
