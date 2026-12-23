module Main where

import Prelude

import Data.Array as Array
import Data.Maybe (Maybe(..), fromMaybe)
import Data.Tuple (Tuple(..))
import Effect (Effect)
import Effect.Console (log)

data Shape = Circle Int | Square Int

instance Show Shape where
  show (Circle radius) = "Circle " <> show radius
  show (Square side) = "Square " <> show side

area :: Shape -> Int
area (Circle radius) = 3 * radius * radius
area (Square side) = side * side

main :: Effect Unit
main = do
  let numbers = Array.range 1 10
  log (show numbers)
  log (show (Array.range 5 (-2)))
  log (show (Array.replicate 3 "x") <> show (Array.replicate 0 1))
  log (show (Array.length numbers))
  log (show (Array.uncons [ 1, 2, 3 ]) <> show (Array.uncons ([] :: Array Int)))
  log (show (Array.index numbers 3) <> show (Array.index numbers 10) <> show (Array.index numbers (-1)))
  log (show (Array.findIndex (_ > 4) numbers) <> show (Array.findLastIndex (_ < 4) numbers))
  log (show (Array.findIndex (_ > 40) numbers))
  log (show (Array.findMap (\value -> if value > 6 then Just (value * 10) else Nothing) numbers))
  log (show (Array.insertAt 2 99 [ 1, 2, 3 ]) <> show (Array.insertAt 9 99 [ 1, 2, 3 ]))
  log (show (Array.deleteAt 0 [ 1, 2, 3 ]) <> show (Array.deleteAt 3 [ 1, 2, 3 ]))
  log (show (Array.updateAt 1 42 [ 1, 2, 3 ]) <> show (Array.updateAt 5 42 [ 1, 2, 3 ]))
  log (show (Array.reverse numbers))
  log (show (Array.concat [ [ 1 ], [], [ 2, 3 ] ]))
  log (show (Array.filter (\value -> value `mod` 3 == 0) numbers))
  let parts = Array.partition (_ > 5) numbers
  log (show parts.yes <> " " <> show parts.no)
  log (show (Array.scanl (+) 0 numbers) <> show (Array.scanr (+) 0 [ 1, 2, 3 ]))
  log (show (Array.sort [ 5, 3, 9, 1, 7, 3, 8, 2 ]))
  log (show (Array.sortBy (comparing area) [ Square 4, Circle 1, Square 2, Circle 2 ]))
  log (show (Array.sortWith negate numbers))
  log (show (Array.slice 2 5 numbers) <> show (Array.slice (-3) (-1) numbers) <> show (Array.slice 6 2 numbers))
  log (show (Array.take 3 numbers) <> show (Array.drop 8 numbers))
  log (show (Array.zipWith (*) [ 1, 2, 3 ] [ 4, 5, 6, 7 ]))
  log (show (Array.zip [ "a", "b" ] [ 1, 2, 3 ]))
  log (show (Array.any (_ > 9) numbers) <> show (Array.all (_ > 9) numbers))
  log (show (Array.fromFoldable (Just 4)) <> show (Array.fromFoldable (Nothing :: Maybe Int)))
  log (show (Array.head numbers) <> show (Array.last numbers) <> show (Array.tail [ 1 ]))
  log (show (Array.nub [ 1, 2, 1, 3, 2 ]) <> show (Array.groupAll [ 3, 1, 1, 2, 3, 3 ]))
  log (show (Array.foldl (+) 0 numbers) <> show (Array.mapMaybe (\value -> if value > 8 then Just value else Nothing) numbers))
  log (show (Array.cons 0 [ 1 ]) <> show (Array.snoc [ 1 ] 2) <> show (Array.null []) <> show (Array.elem 3 numbers))
  log (show (fromMaybe 0 (Array.index numbers 2)))
  log (show (map (\(Tuple key value) -> key <> show value) (Array.zip [ "k" ] [ 9 ])))
