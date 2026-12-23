module Main where

import Prelude

inferredAlpha = const (\x -> x + 1) (inferredBeta 1)

inferredBeta x = inferredAlpha x

laterInferredBeta x = laterInferredAlpha x

laterInferredAlpha = const (\x -> x + 1) (laterInferredBeta 1)

checkedAlpha :: Array Int -> Array String
checkedAlpha = const (map show) (checkedBeta 1)

checkedBeta x = checkedAlpha [ x + 1 ]

laterCheckedBeta x = laterCheckedAlpha [ x + 1 ]

laterCheckedAlpha :: Array Int -> Array String
laterCheckedAlpha = const (map show) (laterCheckedBeta 1)
