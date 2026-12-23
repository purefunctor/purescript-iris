module Main where

data Box a = Box a

data Pair a b = Pair a b

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

make :: forall a. Int -> Box (a -> a)
make _ = Box (\x -> x)

run :: forall a. (forall b. Box b -> a) -> a
run f = f (Box 0)

unusedVariable = case run (\box -> box) of
  Box _ -> useIdentity (make 1)

unusedPattern =
  let
    Box _ = run (\box -> box)
  in
    0

escapingVariable = case run (\box -> box) of
  Box value -> [ value ]

escapingUse = case run (\box -> box) of
  Box value -> case make 1 of
    box -> Pair value (useIdentity box)
