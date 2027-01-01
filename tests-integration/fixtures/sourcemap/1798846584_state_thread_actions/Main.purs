module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array.ST as Array

collect :: Int -> Array Int
collect n = ST.run do
  array <- Array.new
  size <- Array.push n array
  _ <- Array.push (n + size) array
  Array.unsafeFreeze array

empty :: Unit -> Array Int
empty _ = Array.run Array.new
