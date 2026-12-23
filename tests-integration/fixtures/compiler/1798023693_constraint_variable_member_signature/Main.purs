module Main where

data Dict :: Type -> Type
data Dict a = Dict

class Value a where
  value :: a

instance Value Int where
  value = 42

class Handler a where
  handle :: forall (c :: Constraint). c => a -> Dict (c => Int) -> Int

instance Handler Int where
  handle :: forall (c :: Constraint). c => Int -> Dict (c => Int) -> Int
  handle n _ = n

test :: Int
test = handle 7 (Dict :: Dict (Value Int => Int))

class Run (c :: Constraint) where
  run :: c => Dict (c => Int) -> Int

instance Run c where
  run :: c => Dict (c => Int) -> Int
  run _ = 4

testRun :: Int
testRun = run (Dict :: Dict (Value Int => Int))
