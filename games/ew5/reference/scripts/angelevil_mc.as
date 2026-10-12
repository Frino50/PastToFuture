package
{
   import Game.System.GameObject.Character.Angel;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol188")]
   public dynamic class angelevil_mc extends Angel
   {
      
      public function angelevil_mc()
      {
         super();
         addFrameScript(45,this.frame46,80,this.frame81,229,this.frame230,281,this.frame282);
      }
      
      internal function frame46() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame81() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame230() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame282() : *
      {
         stop();
      }
   }
}

