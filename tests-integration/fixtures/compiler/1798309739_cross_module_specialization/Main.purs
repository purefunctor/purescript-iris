module Main where

import Data.Maybe (Maybe)
import Library (Tree, capture, keep, member, twice)
import Prelude (class Eq, eq, negate, otherwise, (+))

partial :: Int -> Array Int
partial n = let f = capture n in [ f 2, f 3 ]

discarded :: Boolean -> Int
discarded b
  | b = keep 42 (capture (-1) 0)
  | otherwise = 7

shared :: Int -> Array { value :: Int }
shared n = twice { value: n }

captured :: Int -> Int -> { value :: Int }
captured n = keep { value: n }

data Middle = Empty | Item Int

derive instance eqMiddle :: Eq Middle

type Row = { first :: Int, middle :: Maybe Middle, last :: String }

same :: Row -> Row -> Boolean
same x y = eq x y

four :: (Int -> Int) -> Int -> Int
four f i = f (f (f (f i)))

large :: Int -> Array Int
large n =
  let
    step i = capture i 0 + 1
    sixteen = four (four step)
    seed = capture n
    run = four (four (four sixteen))
  in [ run (seed 3), run (seed 4 + 1), run (seed 5 + 2), run (seed 6 + 3) ]

membership :: Number -> Tree Number -> Array Boolean
membership key tree =
  [ member key tree, member 1.0 tree, member 2.0 tree, member 3.0 tree, member 4.0 tree
  , member 5.0 tree, member 6.0 tree, member 7.0 tree, member 8.0 tree, member 9.0 tree
  ]
