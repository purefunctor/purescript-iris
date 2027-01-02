module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array (length)
import Data.Array.ST as Array
import Foreign.Object as Object
import Foreign.Object.ST as Mutable
import Foreign.Object.ST.Unsafe as Unsafe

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

snapshots :: Array Int -> { frozen :: Array Int, cloned :: Array Int, size :: Int }
snapshots input = ST.run do
  source <- Array.thaw input
  target <- Array.clone source
  _ <- Array.push 7 source
  frozen <- Array.freeze source
  _ <- Array.push 11 source
  _ <- Array.push 13 target
  size <- Array.length source
  cloned <- Array.unsafeFreeze target
  pure { frozen, cloned, size }

views :: Int -> { live :: Object.Object Int, frozen :: Object.Object Int }
views n = ST.run do
  object <- Mutable.new
  live <- Unsafe.unsafeFreeze object
  frozen <- Object.freezeST object
  _ <- Mutable.poke "n" n object
  pure { live, frozen }

deferred :: forall h. (Int -> Array Int) -> ST.ST h (Array Int)
deferred read = do
  target <- Array.thaw (read 1)
  Array.freeze target

prepend :: Int -> Array Int
prepend n = ST.run do
  array <- Array.unsafeThaw [ n ]
  _ <- Array.unshift 12 array
  size <- length <$> Array.unsafeFreeze array
  _ <- Array.push size array
  Array.unsafeFreeze array
