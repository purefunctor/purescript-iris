module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array as Array
import Data.Array.ST as STArray
import Data.Array.ST.Partial as STPartial
import Data.Maybe (Maybe(..))
import Effect (Effect)
import Effect.Console (log)
import Partial.Unsafe (unsafePartial)

squares :: Int -> Array Int
squares limit = ST.run do
  array <- STArray.new
  ST.for 0 limit \index -> void (STArray.push (index * index) array)
  STArray.unsafeFreeze array

edited :: Array String
edited = ST.run do
  array <- STArray.thaw [ "a", "b", "c", "d", "e" ]
  removed <- STArray.splice 1 2 [ "x", "y", "z" ] array
  _ <- STArray.pushAll removed array
  _ <- STArray.unshiftAll [ "start" ] array
  first <- STArray.shift array
  last <- STArray.pop array
  _ <- STArray.push (show first <> show last) array
  _ <- STArray.poke 0 "poked" array
  _ <- STArray.poke 99 "ignored" array
  peeked <- STArray.peek 1 array
  missing <- STArray.peek 42 array
  _ <- STArray.push (show peeked <> show missing) array
  STArray.unsafeFreeze array

shrunk :: Array Int
shrunk = ST.run do
  array <- STArray.thaw (Array.range 1 8)
  _ <- STArray.splice 2 5 [] array
  STArray.freeze array

sorted :: Array Int
sorted = ST.run do
  array <- STArray.thaw [ 5, 1, 4, 2, 3, 2 ]
  _ <- STArray.sortBy (flip compare) array
  copy <- STArray.clone array
  _ <- STArray.poke 0 100 copy
  length <- STArray.length copy
  _ <- STArray.push length array
  STArray.unsafeFreeze array

indexed :: Array String
indexed = ST.run do
  array <- STArray.thaw [ "p", "q" ]
  pairs <- STArray.toAssocArray array
  pure (map (\pair -> pair.value <> show pair.index) pairs)

partial :: Array Int
partial = ST.run do
  array <- STArray.unsafeThaw (Array.range 1 4)
  value <- unsafePartial (STPartial.peek 2 array)
  unsafePartial (STPartial.poke 0 (value * 10) array)
  STArray.unsafeFreeze array

reversedUnique :: Array Int
reversedUnique = Array.reverse (Array.range 1 6)

withArray :: Array Int
withArray = ST.run (STArray.withArray (\array -> STArray.push 0 array) [ 7, 8 ])

main :: Effect Unit
main = do
  log (show (squares 12))
  log (show edited)
  log (show shrunk)
  log (show sorted)
  log (show indexed)
  log (show partial)
  log (show reversedUnique)
  log (show withArray)
  log (show (Array.updateAt 2 0 (Array.range 1 4)))
  log (show (Array.nub [ 3, 1, 3, 2, 1 ]) <> show (Array.sort [ 9, 7, 8 ]))
  log (show (Array.foldRecM (\total value -> if value > 3 then Nothing else Just (total + value)) 0 [ 1, 2 ]))
