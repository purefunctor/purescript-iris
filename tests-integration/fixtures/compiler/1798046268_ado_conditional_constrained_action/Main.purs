module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

data Effect a = Effect a

data Box a = Box a

newBox :: forall a. Effect (Box (a -> a))
newBox = Effect (Box \value -> value)

useIdentity :: Box (forall a. a -> a) -> Int
useIdentity (Box function) = function 5

run :: forall a. Effect a -> a
run (Effect value) = value

map :: forall a b. (a -> b) -> (Offset => Effect a) -> Effect b
map function effect = case effect of
  Effect value -> Effect (function value)

result :: Int
result = run ado
  box <- if true then newBox else newBox
  in useIdentity box
