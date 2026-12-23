module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data NonEmpty a = NonEmpty a (Array a)

data Cell a = Cell

data Effect a = Effect

map :: forall a b. (a -> b) -> Effect a -> Effect b
map _ _ = Effect

apply :: forall a b. Effect (a -> b) -> Effect a -> Effect b
apply _ _ = Effect

newBox :: forall a. Effect (Box (a -> a))
newBox = Effect

newBoxes :: forall a. Effect (NonEmpty (Box (a -> a)))
newBoxes = Effect

newArray :: forall a. Effect (Array (Box (a -> a)))
newArray = Effect

newRecord :: forall a. Effect { box :: Box (a -> a) }
newRecord = Effect

newPair :: forall a. Effect (Tuple (Cell a) (Box (a -> a)))
newPair = Effect

newBoxPair :: forall a. Effect (Tuple (Box (a -> a)) (Box (a -> a)))
newBoxPair = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

useBoxes :: forall a. Array a -> Int -> Int
useBoxes _ size = size

validRepeatedParameter = ado
  NonEmpty box _ <- newBoxes
  in useIdentity box

validArray = ado
  [ box, _ ] <- newArray
  in useIdentity box

validNamed = ado
  whole@(Box _) <- newBox
  in useIdentity whole

validNamedField = ado
  { box: whole@(Box _) } <- newRecord
  in useIdentity whole

validStatements = ado
  first <- newBox
  second <- newBox
  in useBoxes [ first, second ] (useIdentity first)

validStatementParts = ado
  first@(Box _) <- newBox
  Box second <- newBox
  third <- newBox
  in useBoxes [ first, Box second, third ] (useIdentity third)

validStatementArray = ado
  boxes <- newArray
  box <- newBox
  in useBoxes [ boxes, [ box ] ] (useIdentity box)

escapingNamed = ado
  Tuple _ whole@(Box _) <- newPair
  in useIdentity whole

escapingSameType = ado
  Tuple first _ <- newBoxPair
  in useIdentity first
