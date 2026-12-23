module Main where

data Box a = Box a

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

makeApplied :: forall a. Int -> Effect (Box (a -> a))
makeApplied _ = Effect

makeConstrained :: forall a. Arrow (a -> a) => Effect (Box (a -> a))
makeConstrained = Effect

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

escapingMap = ado
  (box :: Box (forall a. a -> a)) <- map swapper newCell
  in useIdentity box

escapingApply = ado
  _ <- newCell
  (box :: Box (forall a. a -> a)) <- map swapper newCell
  in useIdentity box

escapingNested = ado
  (box :: Box (forall a. a -> a)) <- ado
    cell <- newCell
    in swapper cell
  in useIdentity box

escapingLocal = ado
  (box :: Box (forall a. a -> a)) <- local
  in useIdentity box
  where
  local = map swapper newCell

validMap = ado
  (box :: Box (forall a. a -> a)) <- makeEffect
  in useIdentity box

validApply = ado
  _ <- newCell
  (box :: Box (forall a. a -> a)) <- makeEffect
  in useIdentity box

validConstrained = ado
  (box :: Box (forall a. a -> a)) <- makeConstrained
  in useIdentity box

validApplied = ado
  (box :: Box (forall a. a -> a)) <- makeApplied 1
  in useIdentity box
