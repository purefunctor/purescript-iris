module Main where

type Handler = { run :: Int -> Int, other :: Int -> Int }

selected :: Handler -> Int
selected row =
  (\a ->
    (\b ->
      (\c -> (\run -> run 7) (if c then row.run else row.other))
        (if b then b else false))
      (if a then a else false)) true

conditional :: Handler -> Int
conditional row =
  (\a -> (\b -> (if b then row.run else row.other) 7)
    (if (if a then true else false) then a else false)) true

guarded :: Handler -> Int
guarded row =
  (\a -> (\b -> (\run -> run 7) (if b then row.run else row.other))
    (case a, row of
      flag@true, _ | flag -> true
      _, _ -> false)) true

folded :: Handler -> Int
folded row =
  (\a -> (\b -> (\run -> run 7) (if b then row.run else row.other))
    (case a, row of
      flag@true, _ | flag -> true
      _, _ -> false)) (if true then true else false)

indirect :: Handler -> Int
indirect row =
  (\a -> (\b -> (\c -> (\run -> run 7) (if c then row.run else row.other))
    (case b of
      true | b -> true
      _ -> false)) (if a then a else false)) true

alias :: Handler -> Int
alias row =
  (\a -> (\b -> (\run -> run 7) (if b then row.run else row.other))
    (let flag = a in case flag of value -> value)) true

operand :: Handler -> Int
operand row =
  { value: (\a -> (\b -> (if b then row.run else row.other) 7)
      (if a then a else false)) true
  }.value

literalGuard :: Handler -> Int
literalGuard row =
  let
    flag = case (if true then true else false) of
      true | true -> true
      _ -> false
  in (\run -> run 7) (if flag then row.run else row.other)

literalInput :: Handler -> Int
literalInput row = (\run -> run 7) (case (if true then true else false) of
  true -> row.run
  _ -> row.other)
