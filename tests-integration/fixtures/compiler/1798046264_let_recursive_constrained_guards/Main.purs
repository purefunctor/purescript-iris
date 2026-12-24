module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

data Box a = Box a

constant :: Offset => Int -> Int
constant _ = offset

never :: Box (Offset => Int -> Int) -> (Int -> Int) -> Boolean
never _ _ = false

choose condition function =
  let
    chosen
      | condition = function
      | never (Box function) (\value -> chosen value) = function
      | true = function
  in
    chosen 1

results :: Array Int
results = [choose true constant, choose false constant]
