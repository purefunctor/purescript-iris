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

map :: forall a b. (Offset => a -> b) -> Effect a -> Effect b
map function (Effect value) = Effect (function value)

result :: Int
result = run ado
  box <- newBox
  in useIdentity box
