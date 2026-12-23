module Main where

data Box a = Box a

data Tuple a b = Tuple a b

data Cell a = Cell

data Effect a = Effect

bind :: forall a b. Effect a -> (a -> Effect b) -> Effect b
bind _ _ = Effect

pure :: forall a. a -> Effect a
pure _ = Effect

newCell :: forall a. Effect (Cell a)
newCell = Effect

swapper :: forall a. Cell a -> Box (a -> a)
swapper _ = Box (\x -> x)

newBox :: forall a. Effect (Box (a -> a))
newBox = Effect

emptyCell :: forall a. Cell a
emptyCell = Cell

make :: forall a. Int -> Box (a -> a)
make _ = Box (\x -> x)

emptyBox :: forall a. Box (a -> a)
emptyBox = Box (\x -> x)

emptyPair :: forall a. Tuple Int (Box (a -> a))
emptyPair = Tuple 1 emptyBox

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

size :: forall a. Array a -> Int
size _ = 0

usedOnceMore = case emptyBox of
  box -> Tuple (useIdentity box) (size [ box ])

usedOnceBefore = case make 1 of
  box -> Tuple (size [ box ]) (useIdentity box)

matchedAgain = case make 1 of
  box -> Tuple (useIdentity box) (case box of _ -> 1)

nestedPattern = case emptyPair of
  Tuple _ named@box -> Tuple (useIdentity box) (size [ named, box ])

escapingBind = case newCell of
  effect -> bind effect (\cell -> pure (useIdentity (swapper cell)))

escapingDo = case newCell of
  effect -> do
    cell <- effect
    pure (useIdentity (swapper cell))

escapingContinuation = case newBox of
  effect -> bind effect (\box -> pure (useIdentity box))

escapingLambda = case emptyCell of
  cell -> (\inner -> useIdentity (swapper inner)) cell
