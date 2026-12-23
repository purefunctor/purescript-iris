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

swapEffect :: forall a. Cell a -> Effect (Box (a -> a))
swapEffect cell = pure (swapper cell)

useEffect :: Effect (Box (forall a. a -> a)) -> Int
useEffect _ = 0

escapingLambda = case bind newCell (\cell -> pure (swapper cell)) of
  effect -> useEffect effect

escapingLocal = case bind newCell handler of
  effect -> useEffect effect
  where
  handler cell = pure (swapper cell)

escapingPartialApplication = case bind newCell swapEffect of
  effect -> useEffect effect
