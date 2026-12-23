module Main where

data K :: Type -> Type
data K a = K

class Num a where
  num :: K a -> Int

instance Num Int where
  num _ = 1

class Pick a where
  pick :: forall (c :: Constraint) (d :: Constraint). c => d => a -> K (c => Int) -> K (d => Int) -> (c => Int) -> Array Int

instance Pick Int where
  pick :: forall (c :: Constraint) (d :: Constraint). c => Int -> K (c => Int) -> K (d => Int) -> (c => Int) -> Array Int
  pick n _ _ x = [ n, x ]

test :: Array Int
test = pick 5 (K :: K (Num Int => Int)) (K :: K (Num Int => Int)) (num (K :: K Int))
