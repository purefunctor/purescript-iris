module Main where

class First a where
  first :: a -> Int

instance First Int where
  first value = value

class Second a where
  second :: a -> Int

instance Second String where
  second _ = 20

class Combine a where
  combine :: a -> a -> a

instance Combine Int where
  combine left _ = left

class Bind m where
  bind :: forall a b. m a -> (a -> m b) -> m b

class Wrap m where
  wrap :: forall a. a -> m a

data Box a = Box a

instance Bind Box where
  bind (Box value) next = next value

instance Wrap Box where
  wrap = Box

infix_ x y = first x `combine` second y

bound x = do
  value <- wrap (first x)
  wrap value

infixResult :: Int
infixResult = infix_ 1 "a"

boundResult :: Int
boundResult = case bound 2 of
  Box value -> value
