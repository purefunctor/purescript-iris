module Main where

data K :: Type -> Type
data K a = K

class Num a where
  num :: K a -> Int

instance Num Int where
  num _ = 1

instance Num String where
  num _ = 2

class Pick a where
  pick :: forall (c :: Constraint) (d :: Constraint). c => d => a -> K (c => Int) -> K (d => Int) -> (c => Int) -> (d => Int) -> Array Int

instance Pick Int where
  pick :: forall (c :: Constraint) (d :: Constraint). d => c => Int -> K (c => Int) -> K (d => Int) -> (c => Int) -> (d => Int) -> Array Int
  pick _ _ _ x y = [ x, y ]

test :: Array Int
test = pick 0 (K :: K (Num Int => Int)) (K :: K (Num String => Int)) (num (K :: K Int)) (num (K :: K String))
