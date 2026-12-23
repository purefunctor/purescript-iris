module Main where

data Box a = Box a

box :: Int -> Box Int
box value = Box value

parameter bind = do
  x <- box bind
  box x
