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

newBox :: forall a. Effect (Box (a -> a))
newBox = Effect

newBoxAt :: forall a. Int -> Effect (Box (a -> a))
newBoxAt _ = Effect

newArrowAt :: forall a. Arrow (a -> a) => Int -> Effect (Box (a -> a))
newArrowAt _ = Effect

newCell :: forall a. Effect (Cell a)
newCell = Effect

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

make :: forall a. Int -> Box (a -> a)
make _ = Box (\x -> x)

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

validAnnotated flag = ado
  (box :: Box (forall a. a -> a)) <- if flag then newBoxAt 1 else newBoxAt 2
  in useIdentity box

validIf flag = ado
  box <- if flag then newBox else newBoxAt 1
  in useIdentity box

validCase flag = ado
  box <- case flag of
    true -> newBoxAt 1
    _ | flag -> newBoxAt 2
      | true -> newBox
  in useIdentity box

validLet = ado
  box <- let index = 1 in newBoxAt index
  in useIdentity box

validNested flag = ado
  box <- if flag then (let index = 1 in newBoxAt index) else newBox
  in useIdentity box

validConstrained flag = ado
  box <- if flag then newArrowAt 1 else newArrowAt 2
  in useIdentity box

escapingBranch flag = ado
  box <- if flag then map swapper newCell else newBox
  in useIdentity box

escapingLocal flag = ado
  box <- if flag then local else local
  in useIdentity box
  where
  local = map swapper newCell

escapingLet = ado
  box <- let index = 1 in local
  in useIdentity box
  where
  local = map swapper newCell

escapingCase flag = case (if flag then make 1 else make 2) of
  box -> useIdentity box
