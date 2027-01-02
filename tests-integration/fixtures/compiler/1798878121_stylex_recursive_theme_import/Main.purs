module Main where

import Iris.StyleX as StyleX
import Tokens (variables)

theme = StyleX.createTheme variables { accent: "red" }
