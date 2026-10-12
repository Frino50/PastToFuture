package
{
   import Game.System.GameObject.Character.Tiger;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2991")]
   public dynamic class tigerevil_mc extends Tiger
   {
      
      public function tigerevil_mc()
      {
         super();
         addFrameScript(33,this.frame34,54,this.frame55,120,this.frame121,135,this.frame136,146,this.frame147,154,this.frame155,164,this.frame165,208,this.frame209);
      }
      
      internal function frame34() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame55() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame121() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame136() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame147() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame155() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame165() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame209() : *
      {
         stop();
      }
   }
}

