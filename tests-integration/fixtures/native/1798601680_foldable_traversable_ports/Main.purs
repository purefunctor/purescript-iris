module Main where

import Prelude

import Data.Foldable (foldMap, foldl, foldr, for_, intercalate, sum, traverse_)
import Data.FunctorWithIndex (mapWithIndex)
import Data.Maybe (Maybe(..))
import Data.Traversable (sequence, traverse)
import Effect (Effect)
import Effect.Console (log)
import Effect.Ref as Ref

halve :: Int -> Maybe Int
halve value = if value `mod` 2 == 0 then Just (value / 2) else Nothing

main :: Effect Unit
main = do
  let numbers = [ 2, 4, 6, 8, 10, 12, 14 ]
  log (show (foldr (\value rest -> show value <> ":" <> rest) "end" numbers))
  log (show (foldl (\total value -> total * 2 + value) 0 numbers))
  log (show (sum numbers))
  log (intercalate ", " [ "x", "y", "z" ])
  log (foldMap show numbers)
  log (show (mapWithIndex (\index value -> index * 100 + value) numbers))
  log (show (traverse halve numbers))
  log (show (traverse halve [ 2, 4, 5, 8, 10 ]))
  log (show (traverse halve ([] :: Array Int)))
  log (show (sequence [ [ 1, 2 ], [ 3 ], [ 4, 5 ] ]))
  counter <- Ref.new 0
  results <- traverse (\value -> Ref.modify (_ + value) counter) numbers
  log (show results)
  traverse_ (\value -> log ("item " <> show value)) [ 1, 2, 3 ]
  for_ [ "a", "b" ] log
