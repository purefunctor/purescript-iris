module Main where

class Secret where
  secret :: Int

plus :: Int -> Secret => Int
plus value = value

bind :: (Secret => Int) -> (Int -> Int) -> Int
bind _ next = next 1

map :: (Int -> Int) -> (Secret => Int) -> Int
map function _ = function 2

bound :: Int
bound = do
  value <- plus secret
  value

mapped :: Int
mapped = ado
  value <- plus secret
  in value
