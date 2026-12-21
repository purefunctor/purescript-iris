module Main where

import Iris.StyleX as StyleX

styles = StyleX.create
  { base: { color: "red" }
  , active: { color: "blue" }
  }

base = StyleX.className styles.base

button enabled = StyleX.className [ styles.base, StyleX.conditional enabled styles.active ]

dynamic :: StyleX.DynamicStyle -> String
dynamic style = StyleX.className style
