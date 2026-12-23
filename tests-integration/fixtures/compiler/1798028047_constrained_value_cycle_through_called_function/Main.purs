module Main where

import Prelude

alpha = const (map show) (beta 1)

beta x = alpha [ x + 1 ]

laterBeta x = laterAlpha [ x + 1 ]

laterAlpha = const (map show) (laterBeta 1)
