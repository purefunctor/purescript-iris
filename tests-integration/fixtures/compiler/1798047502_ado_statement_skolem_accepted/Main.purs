module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

data Effect a = Effect

map :: forall a b. (a -> b) -> Effect a -> Effect b
map _ _ = Effect

apply :: forall a b. Effect (a -> b) -> Effect a -> Effect b
apply _ _ = Effect

newBox :: forall a. Effect (Box (a -> a))
newBox = Effect

newCell :: forall a. Effect (Cell a)
newCell = Effect

newPair :: forall a. Effect (Tuple (Cell a) (Box (a -> a)))
newPair = Effect

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

same :: forall a. a -> a -> Int
same _ _ = 0

acceptedStatements = ado
  box <- newBox
  cell <- newCell
  in Tuple (same box (swapper cell)) (useIdentity box)

acceptedPair = ado
  Tuple _ first <- newPair
  second <- newBox
  in Tuple (same first second) (useIdentity second)

rejectedPair = ado
  Tuple _ first <- newPair
  second <- newBox
  in Tuple (same first second) (useIdentity first)
