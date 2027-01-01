module Main where

import Data.Tuple (Tuple(..))

type Row = { run :: Int -> Int }

returned :: Row -> Int
returned row = (case Tuple row 0 of Tuple target _ -> target.run) 7

computed :: (Int -> Row) -> Int
computed make = (case Tuple (make 1) 0 of Tuple target other -> target.run) 7

named :: Row -> Int
named row = (let pair@(Tuple target _) = Tuple row 0 in target.run) 7

record :: Row -> Int
record row = (let { target } = { target: row } in target.run) 7

array :: Row -> Int
array row =
  (case [row] of
    [target] -> target.run
    _ -> row.run) 7

newtype Wrapped = Wrapped Row

erased :: Row -> Int
erased row = (case Wrapped row of Wrapped target -> target.run) 7

direct :: Row -> Int
direct row = case Tuple row 0 of Tuple target _ -> target.run 7
