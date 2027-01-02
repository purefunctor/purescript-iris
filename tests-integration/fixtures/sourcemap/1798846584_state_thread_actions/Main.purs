module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array.ST as Array
import Foreign.Object as Object
import Foreign.Object.ST as Mutable

collect :: Int -> Array Int
collect n = ST.run do
  array <- Array.new
  size <- Array.push n array
  _ <- Array.push (n + size) array
  Array.unsafeFreeze array

empty :: Unit -> Array Int
empty _ = Array.run Array.new

update :: Int -> Object.Object Int
update n = Object.runST do
  object <- Mutable.new
  Mutable.poke "first" n object
    >>= Mutable.poke "last" 3
    >>= Mutable.delete "first"
