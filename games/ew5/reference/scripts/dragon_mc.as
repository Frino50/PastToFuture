package
{
   import Game.System.GameObject.Character.Dragon;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2412")]
   public dynamic class dragon_mc extends Dragon
   {
      
      public function dragon_mc()
      {
         super();
         addFrameScript(39,this.frame40,71,this.frame72,144,this.frame145,176,this.frame177);
      }
      
      internal function frame40() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame72() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame145() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame177() : *
      {
         stop();
      }
   }
}

