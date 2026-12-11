module Main where

data Box a = Box a

localNonAdjacent :: Int
localNonAdjacent =
  let
    y = 1
    z = 3
    y = 2
  in
    y

localDuplicateSignature :: Int
localDuplicateSignature =
  let
    x :: Int
    x :: String
    x = 1
  in
    x

localShadowAcrossPattern :: Int
localShadowAcrossPattern =
  let
    a = 1
    Box _ = Box 2
    a = 3
  in
    a
