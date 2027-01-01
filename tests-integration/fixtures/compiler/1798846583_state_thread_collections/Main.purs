module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array.ST as Array
import Foreign.Object as Object
import Foreign.Object.ST as Mutable

empty :: Unit -> Object.Object Int
empty _ = Object.runST Mutable.new

build :: (Int -> Int) -> Object.Object Int
build f = Object.runST do
  object <- Mutable.new
  _ <- Mutable.poke "first" (f 3) object
  Mutable.poke "last" (f 1) object

reuse :: Int -> { left :: Array Int, right :: Array Int }
reuse n = ST.run do
  let allocate = do
        array <- Array.new
        _ <- Array.push n array
        pure array
  a <- allocate
  b <- allocate
  _ <- Array.push 9 a
  left <- Array.unsafeFreeze a
  right <- Array.unsafeFreeze b
  pure { left, right }

append :: (Int -> Int) -> Array Int -> Array Int
append f input = Array.run do
  array <- Array.unsafeThaw input
  size <- Array.push (f 3) array
  _ <- Array.push (f size) array
  pure array

copy :: Array Int -> Array Int
copy input = Array.run do
  array <- Array.thaw input
  _ <- Array.push 19 array
  pure array
