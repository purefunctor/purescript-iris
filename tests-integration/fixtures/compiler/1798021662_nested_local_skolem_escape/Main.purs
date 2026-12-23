module Main where

data Box a = Box a

data Cell a = Cell

data Pair a b = Pair a b

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

run :: forall a. (forall b. Box b -> a) -> a
run f = f (Box 0)

discard :: forall a. a -> Int
discard _ = 0

escapingNested _ = outer Cell
  where
  outer cell = inner 1
    where
    inner _ = useIdentity (swapper cell)

escapingNestedRun :: Int
escapingNestedRun = outer 1
  where
  outer _ = inner 1
    where
    inner _ = discard (run (\box -> box))

validOuterSkolem :: Int
validOuterSkolem = run (\box -> let pair x = Pair box x in discard (pair 1))

validNestedRun :: Int
validNestedRun = outer 1
  where
  outer _ = inner 1
    where
    inner size = run (\_ -> size)
