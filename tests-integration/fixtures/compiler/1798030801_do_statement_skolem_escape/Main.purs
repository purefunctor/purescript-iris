module Main where

data Box a = Box a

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

make :: forall a. a -> Box (a -> a)
make _ = Box (\x -> x)

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity _ = 0

identities :: Box (forall a. a -> a)
identities = Box (\x -> x)

escapingBinder = do
  cell <- newCell
  (box :: Box (forall a. a -> a)) <- pure (swapper cell)
  pure (useIdentity box)

escapingInnerBinder = do
  (box :: Box (forall a. a -> a)) <- bind newCell (\cell -> pure (swapper cell))
  pure (useIdentity box)

escapingUse = do
  box <- newBox
  pure (useIdentity box)
  where
  newBox :: forall a. Effect (Box (a -> a))
  newBox = Effect

escapingMatchedDo value = case (do
    box <- pure (make value)
    (matched :: Box (forall a. a -> a)) <- pure box
    pure (useIdentity matched)) of
  effect -> effect

escapingResult cell = case (do
    _ <- cell
    _ <- cell
    identities) of
  _ -> 0
  where
  bind :: forall a. Cell a -> (Cell a -> Box (forall b. b -> b)) -> Box (a -> a)
  bind _ _ = Box (\x -> x)

validBinder :: Effect (Box (Int -> Int))
validBinder = do
  (box :: Box (Int -> Int)) <- pure (make 1)
  pure box
