module Main where

import Prelude

import Control.Monad.ST (ST)
import Control.Monad.ST as ST
import Control.Monad.ST.Ref (STRef)
import Control.Monad.ST.Ref as STRef

newCounter :: forall r. Int -> ST r (STRef r Int)
newCounter value = STRef.new value

readCounter :: forall r. STRef r Int -> ST r Int
readCounter counter = STRef.read counter

resetCounter :: forall r. STRef r Int -> ST r Int
resetCounter counter = STRef.write 0 counter

incrementCounter :: forall r. STRef r Int -> ST r Int
incrementCounter counter = STRef.modify (_ + 1) counter

countTwice :: Int -> Int
countTwice value = ST.run do
  counter <- STRef.new value
  _ <- STRef.modify (_ * 2) counter
  written <- STRef.write (value + 1) counter
  next <- STRef.modify (_ * 10) counter
  current <- STRef.read counter
  pure (written + next + current)

swapCounter :: Int -> { previous :: Int, current :: Int }
swapCounter value = ST.run do
  counter <- STRef.new value
  previous <- STRef.modify' (\old -> { state: old + 1, value: old }) counter
  current <- STRef.read counter
  pure { previous, current }

data Cursor r = Cursor (Int -> Int) (STRef r Int)

advance :: forall r. Cursor r -> ST r Int
advance (Cursor f counter) = do
  i <- STRef.read counter
  _ <- STRef.modify (_ + 1) counter
  pure (f i)

pair :: forall r. Cursor r -> Cursor r -> ST r Int
pair left right = (+) <$> advance left <*> advance right

peek :: forall r. Cursor r -> ST r Int
peek (Cursor f counter) = do
  i <- STRef.read counter
  pure (f i)

triple :: forall r. Cursor r -> ST r Int
triple cursor = do
  a <- peek cursor
  b <- peek cursor
  c <- peek cursor
  pure (a + b + c)

capture :: (Int -> Int) -> Int -> Int
capture observe = ST.run do
  counter <- STRef.new (observe 1)
  before <- STRef.read counter
  after <- STRef.write (observe 2) counter
  pure (\n -> n + before - after)

remaining :: forall r. STRef r Int -> Int -> ST r Int
remaining counter = flip STRef.modify counter <<< (-)

reverseSign :: forall r. STRef r Int -> Int -> ST r Int
reverseSign counter = flip STRef.modify counter <<< const negate
