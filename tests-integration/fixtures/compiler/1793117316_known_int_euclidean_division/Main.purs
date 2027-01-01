module Main where

import Prelude

integerDivide :: Int -> Int -> Int
integerDivide left right = left / right

integerModulo :: Int -> Int -> Int
integerModulo left right = left `mod` right

halveAndRemainder :: Int -> Int
halveAndRemainder value = value / 2 + value `mod` 2

partiallyAppliedDivide :: Int -> Int
partiallyAppliedDivide = div 100

quotients :: Array Int
quotients = [ (-7) / 2, (-7) / (-2), (-2147483648) / (-1), 7 / 0 ]

remainders :: Array Int
remainders = [ (-7) `mod` (-2), (-1) `mod` (-2147483648), (-2147483648) `mod` (-1), 7 `mod` 0 ]

leftAssociated :: Int -> Array Int
leftAssociated value = [ value - 2 - 3, value / 2 / 3, value `mod` 7 `mod` 3 ]
