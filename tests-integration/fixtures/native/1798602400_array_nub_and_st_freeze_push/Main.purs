module Main where

import Prelude

import Control.Monad.ST as ST
import Data.Array as Array
import Data.Array.ST as STA
import Data.Ord (comparing)
import Effect (Effect)
import Effect.Console (log)

pushedAfterFreezes :: Array Int
pushedAfterFreezes = ST.run do
  array <- STA.new
  ST.foreach (Array.range 1 6) \value -> do
    frozen <- STA.unsafeFreeze array
    void (STA.push (value * 10 + Array.length frozen) array)
  STA.unsafeFreeze array

frozenCopyKeepsLength :: { copy :: Array Int, final :: Array Int }
frozenCopyKeepsLength = ST.run do
  array <- STA.thaw [ 1, 2, 3 ]
  copy <- STA.freeze array
  void (STA.push 4 array)
  void (STA.pop array)
  void (STA.pop array)
  void (STA.pushAll [ 5, 6, 7 ] array)
  final <- STA.unsafeFreeze array
  pure { copy, final }

thawedThenPushed :: Array Int
thawedThenPushed = ST.run do
  array <- STA.unsafeThaw (Array.range 1 4)
  void (STA.shift array)
  void (STA.push 5 array)
  void (STA.unshiftAll [ 0 ] array)
  void (STA.splice 1 2 [ 9 ] array)
  STA.unsafeFreeze array

main :: Effect Unit
main = do
  log (show (Array.length (Array.nub (Array.range 1 1000))))
  log (show (Array.nub [ 3, 1, 3, 2, 1, 4, 2 ]))
  log (show (Array.nubBy (comparing (_ `mod` 3)) [ 7, 4, 5, 9, 1, 8, 6 ]))
  log (show (Array.nubBy (comparing negate) (Array.range 1 5)))
  log (show pushedAfterFreezes)
  log (show frozenCopyKeepsLength)
  log (show thawedThenPushed)
