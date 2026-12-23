module Main where

type Labelled = (x :: Int)

type Drop :: Row Type -> Type
type Drop r = Int

data Box a = Box a

class Direct a where
  direct :: a -> Int

class Aliased a where
  aliased :: a -> Int

class Inside a where
  inside :: a -> Int

instance Direct (Drop (x :: Int)) where
  direct value = value

instance Aliased (Drop Labelled) where
  aliased value = value

instance Inside (Box (Drop (x :: Int))) where
  inside (Box value) = value

test :: Array Int
test = [direct 1, aliased 2, inside (Box 3)]
