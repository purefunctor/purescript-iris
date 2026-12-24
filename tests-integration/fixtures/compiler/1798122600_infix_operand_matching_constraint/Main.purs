module Main where

class Secret where
  secret :: Int

plus :: Int -> Secret => Int
plus value = value

ignore :: (Secret => Int) -> Int -> Int
ignore _ value = value

application :: Int
application = plus secret `ignore` 2

binding :: Int
binding = (let value = plus secret in plus value) `ignore` 3
