module Main where

data S :: Type -> Type
data S a = S

class First a b | a -> b

class Second a b | a -> b

instance Second a b => First a (S b)

instance First a b => Second a b

test :: Int
test = first 1
  where
  first :: forall a b. First a b => a -> Int
  first _ = 0
