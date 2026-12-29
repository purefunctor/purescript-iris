module Main where

import Prelude

import Control.Monad.Rec.Class (Step(..), tailRecM)
import Control.Monad.State.Class (get, put)
import Data.Tuple (Tuple(..))
import Uncurried.State (State, runState)

pack :: Int -> Int -> { boxes :: Int, remaining :: Int }
pack size stock = case runState stock (tailRecM fill 0) of
  Tuple boxes remaining -> { boxes, remaining }
  where
  fill :: Int -> State Int (Step Int Int)
  fill boxes = do
    available <- get
    if size <= 0 || available < size then
      pure (Done boxes)
    else do
      put (available - size)
      pure (Loop (boxes + 1))
