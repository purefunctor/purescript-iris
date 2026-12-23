module Main where

data K :: Type -> Type
data K a = K

class Num a where
  num :: K a -> Int

instance Num Int where
  num _ = 1

type Age = Int

need :: forall (c :: Constraint). c => K (c => Int) -> (c => Int) -> Int
need _ x = x

useSynonym :: forall (c :: Type -> Constraint). c Age => K (c Int => Int) -> (c Int => Int) -> Int
useSynonym k x = need k x

test :: Int
test = useSynonym (K :: K (Num Int => Int)) (num (K :: K Int))
