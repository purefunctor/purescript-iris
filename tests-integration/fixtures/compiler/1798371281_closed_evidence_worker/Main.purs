module Main (direct, partial, escaped) where

import Library (pair)

direct :: Int -> Int -> Array Int
direct a b = pair a b

partial :: Int -> Int -> Array Int
partial a = pair a

escaped :: Int -> Int -> Array Int
escaped = pair
