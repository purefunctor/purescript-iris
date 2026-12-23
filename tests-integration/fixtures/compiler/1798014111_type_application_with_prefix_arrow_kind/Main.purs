module Main where

foreign import data Prefix :: (->) Type Type

data Declared :: (->) Type Type
data Declared a = Declared

prefix :: Prefix Int -> Int
prefix _ = 0

declared :: Declared Int -> Int
declared _ = 0
