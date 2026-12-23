module Main where

unary :: Int -> Int
unary a = a

plus :: Int -> Int -> Int
plus a _ = a

infixl 5 unary as <->

tooManyArguments = 1 <-> (\value -> plus value 1)
--                                         $
