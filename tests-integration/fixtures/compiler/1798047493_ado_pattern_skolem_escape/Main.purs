module Main where

data Box a = Box a

data Tuple a b = Tuple a b

infixr 6 Tuple as /\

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

newSized :: forall a. Effect (Tuple Int (Box (a -> a)))
newSized = Effect

newSizedRecord :: forall a. Effect { box :: Box (a -> a), size :: Int }
newSizedRecord = Effect

newPair :: forall a. Effect (Tuple (Cell a) (Box (a -> a)))
newPair = Effect

newRecord :: forall a. Effect { box :: Box (a -> a), cell :: Cell a }
newRecord = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

same :: forall a. a -> a -> Int
same _ _ = 0

validConstructor = ado
  Tuple size box <- newSized
  in Tuple size (useIdentity box)

validRecordField = ado
  { box: box } <- newSizedRecord
  in useIdentity box

validRecordPun = ado
  { box, size } <- newSizedRecord
  in Tuple size (useIdentity box)

validNamed = ado
  named@box <- newBox
  in useIdentity box

escapingConstructor = ado
  Tuple _ box <- newPair
  in useIdentity box

escapingAnnotation = ado
  Tuple _ (box :: Box (forall a. a -> a)) <- newPair
  in useIdentity box

escapingOperator = ado
  _ /\ box <- newPair
  in useIdentity box

escapingNamed = ado
  Tuple cell@Cell box <- newPair
  in useIdentity box

escapingRecordField = ado
  { box: box, cell: _ } <- newRecord
  in useIdentity box

escapingRecordPun = ado
  { box, cell } <- newRecord
  in useIdentity box

escapingMissingField = ado
  { box: box } <- newRecord
  in useIdentity box

escapingStatements = ado
  box <- newBox
  cell <- newCell
  in Tuple (same box (swapper cell)) (useIdentity box)
