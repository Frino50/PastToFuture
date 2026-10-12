package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Guardian extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Guardian()
      {
         super();
      }
      
      public function destroy() : *
      {
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         remove();
      }
      
      public function init(param1:*, param2:*, param3:*, param4:int = 0, param5:String = "unit", param6:String = "ally") : *
      {
         setup(this,param1,param2,param3,param4,param5,param6);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
      }
      
      private function frameHandle(param1:Event) : void
      {
         if(isPaused() == false)
         {
            if(this.currentFrame == 290)
            {
               mGF.soundMgr.playSoundEffect("se_gaia",1);
            }
            if(this.currentFrame == 299 || this.currentFrame == 302 || this.currentFrame == 305 || this.currentFrame == 308 || this.currentFrame == 314 || this.currentFrame == 320 || this.currentFrame == 326 || this.currentFrame == 329 || this.currentFrame == 332 || this.currentFrame == 335 || this.currentFrame == 341 || this.currentFrame == 347 || this.currentFrame == 350 || this.currentFrame == 353 || this.currentFrame == 365 || this.currentFrame == 368)
            {
               if(setHitTest(this,this.boxHit,8,0.2,"stun",1.2,3,0.6))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.strikeEffect(clip.x - Math.random() * 500,clip.y - 40,1,-1);
                  }
                  else
                  {
                     mGF.effectMgr.strikeEffect(clip.x + Math.random() * 500,clip.y - 40,1,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_strike",0.7);
               }
               mGF.soundMgr.playSoundEffect("hit_ground5",0.5);
            }
            if(this.currentFrame == 223)
            {
               setSpeed(67);
            }
            else
            {
               setSpeed(0);
            }
            update();
         }
         if(isEnableDestroy())
         {
            this.destroy();
         }
      }
   }
}

