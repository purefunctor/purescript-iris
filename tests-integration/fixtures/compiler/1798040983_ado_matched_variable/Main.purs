module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

data Effect a = Effect

class Arrow a where
  arrow :: a -> Int

instance Arrow (a -> b) where
  arrow _ = 1

map :: forall a b. (a -> b) -> Effect a -> Effect b
map _ _ = Effect

apply :: forall a b. Effect (a -> b) -> Effect a -> Effect b
apply _ _ = Effect

newCell :: forall a. Effect (Cell a)
newCell = Effect

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

makeEffect :: forall a. Effect (Box (a -> a))
makeEffect = Effect

makeConstrained :: forall a. Arrow (a -> a) => Effect (Box (a -> a))
makeConstrained = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

size :: forall a. Array a -> Int
size _ = 0

validMap = ado
  box <- makeEffect
  in useIdentity box

validApply = ado
  first <- makeEffect
  second <- makeConstrained
  in Tuple (useIdentity first) (useIdentity second)

validLet = ado
  box <- makeEffect
  let used = useIdentity box
  in Tuple used (size [ box ])

escapingAction = ado
  box <- map swapper newCell
  in useIdentity box

escapingLocal = ado
  box <- local
  in useIdentity box
  where
  local = map swapper newCell

escapingArgument = ado
  cell <- newCell
  in useIdentity (swapper cell)
