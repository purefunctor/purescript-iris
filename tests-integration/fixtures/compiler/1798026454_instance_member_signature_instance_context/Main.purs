module Main where

class Value a where
  value :: a

instance Value Int where
  value = 42

data Box a = Box a

class Extract f a where
  extract :: f a -> a

instance Value a => Extract Box a where
  extract :: Value a => Box a -> a
  extract _ = value

extracted :: Int
extracted = extract (Box 7)
