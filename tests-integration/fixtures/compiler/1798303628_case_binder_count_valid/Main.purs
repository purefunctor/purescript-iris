module Main where

data Pair = Pair Int String

select :: Pair -> Boolean -> String
select pair flag = case pair, flag of
  Pair _ text, true -> text
  _, false -> ""
