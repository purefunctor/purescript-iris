module Main where

inferred | false = 1

annotated :: Int
annotated | false = 1

partial :: Partial => Int
partial | false = 1

withFallback :: Int
withFallback | false = 1
withFallback = 2

localGuarded :: Int
localGuarded =
  let
    y | false = 1
  in
    y
