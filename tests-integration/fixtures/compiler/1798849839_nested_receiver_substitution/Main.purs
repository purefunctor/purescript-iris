module Main where

type Handler = { run :: Int -> Int, other :: Int -> Int }

selected :: Handler -> Int
selected row =
  (\a ->
    (\b ->
      (\c -> (\run -> run 7) (if c then row.run else row.other))
        (if b then b else false))
      (if a then a else false)) true

operand :: Handler -> Int
operand row =
  { value: (\a -> (\b -> (if b then row.run else row.other) 7)
      (if a then a else false)) true
  }.value
