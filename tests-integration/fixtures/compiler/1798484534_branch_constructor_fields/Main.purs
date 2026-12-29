module Main where

import Prelude

import Control.Monad.ST (ST)
import Control.Monad.ST as ST
import Effect (Effect)

data Choice a = Empty | Pair a a

pick :: Boolean -> Choice Int -> Int
pick left pair = case pair of
  Empty -> 0
  Pair x y -> if left then x else y

apply :: Boolean -> Choice (Int -> Int) -> Int
apply left pair = case pair of
  Empty -> 0
  Pair f g -> if left then f 1 else g 2

run :: Int -> Boolean -> Choice (Effect Int) -> Effect Int
run count left pair = do
  result <- case pair of
    Empty -> pure 0
    Pair x y -> if left then x else y
  if count <= 0 then pure result else run (count - 1) (not left) pair

share :: Boolean -> Choice Int -> Int -> Int
share left pair = case pair of
  Empty -> identity
  Pair x y -> if left then \n -> n + x else \n -> n + y + y

data Action = Action (forall r. ST r Int) Int

runAction :: Action -> Int
runAction (Action action offset) = ST.run action + offset

data Call = Call (Int -> Int -> Int) Int Int

invoke :: Call -> Int
invoke (Call f x y) = f x y
