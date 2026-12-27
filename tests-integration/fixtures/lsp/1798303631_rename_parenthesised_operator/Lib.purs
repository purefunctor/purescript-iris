module Lib (value, (<?>)) where

value :: Int -> Int -> Int
value a _ = a

infix 5 value as <?>
