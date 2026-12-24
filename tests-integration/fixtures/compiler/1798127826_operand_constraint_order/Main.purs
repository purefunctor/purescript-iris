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

data Pair a b = Pair a b

map :: forall a b. (a -> b) -> Box a -> Box b
map function (Box value) = Box (function value)

apply :: forall a b. Box (a -> b) -> Box a -> Box b
apply (Box function) (Box value) = Box (function value)

keep :: forall a. Int -> a -> a
keep _ value = value

usePolymorphic :: (forall a. a -> a) -> Int -> Int
usePolymorphic function value = function value

infix_ x y = first x `combine` second y

bound x = do
  value <- wrap (first x)
  wrap value

mapped x y = ado
  left <- Box (first x)
  right <- Box (second y)
  in Pair left right

polymorphic x y = keep (first x) `usePolymorphic` second y

infixResult :: Int
infixResult = infix_ 1 "a"

boundResult :: Int
boundResult = case bound 2 of
  Box value -> value

mappedResult :: Int
mappedResult = case mapped 3 "a" of
  Box (Pair left _) -> left

polymorphicResult :: Int
polymorphicResult = polymorphic 1 "a"
