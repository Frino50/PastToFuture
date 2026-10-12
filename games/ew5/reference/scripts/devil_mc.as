package
{
   import Game.System.GameObject.Character.Devil;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1850")]
   public dynamic class devil_mc extends Devil
   {
      
      public function devil_mc()
      {
         super();
         addFrameScript(55,this.frame56,95,this.frame96,234,this.frame235,294,this.frame295);
      }
      
      internal function frame56() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame96() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame235() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame295() : *
      {
         stop();
      }
   }
}

