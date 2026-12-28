module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array.ST as Array
import Library (ignore)

append :: Array Int -> Array Int
append xs = ST.run do
  arr <- Array.new
  ST.foreach xs \x -> ignore (Array.push x arr)
  ignore (Array.push 3 arr)
  ignore (Array.push 7 arr)
  Array.unsafeFreeze arr

callbacks :: (Int -> Int) -> Array (Int -> Unit)
callbacks f = [ ignore f, ignore (\x -> f (x + 1)), ignore (\x -> f (x + 2)) ]
