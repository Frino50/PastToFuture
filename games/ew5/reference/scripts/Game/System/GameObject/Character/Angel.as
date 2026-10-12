package Game.System.GameObject.Character
{
   import flash.display.MovieClip;
   import flash.events.Event;
   
   public class Angel extends CharacterBase
   {
      
      public var boxHit:MovieClip;
      
      public var boxBody:MovieClip;
      
      public function Angel()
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
            if(this.currentFrame == 95)
            {
               if(Math.random() < 0.2)
               {
                  mGF.soundMgr.playSoundEffect("voice_angel",1);
               }
            }
            if(this.currentFrame == 152)
            {
               if(setHitTest(this,this.boxHit,8,0.8,"fly",1,3,0.7))
               {
                  if(isFaceLeft())
                  {
                     mGF.effectMgr.slashEffect(clip.x - 300,clip.y - 100,3,-1);
                  }
                  else
                  {
                     mGF.effectMgr.slashEffect(clip.x + 300,clip.y - 100,3,1);
                  }
                  mGF.soundMgr.playSoundEffect("hit_slash2",0.8);
               }
            }
            if(this.currentFrame == 171 || this.currentFrame == 178 || this.currentFrame == 185 || this.currentFrame == 192 || this.currentFrame == 199)
            {
               if(setHitTest(this,this.boxHit,5,0.2,"fly",1.5,3,1))
               {
                  if(isFaceLeft())
                  {
                     if(this.currentFrame == 171)
                     {
                        mGF.effectMgr.slashEffect(clip.x - 25,clip.y - 70,3,-1);
                     }
                     if(this.currentFrame == 178)
                     {
                        mGF.effectMgr.slashEffect(clip.x - 125,clip.y - 70,3,-1);
                     }
                     if(this.currentFrame == 185)
                     {
                        mGF.effectMgr.slashEffect(clip.x - 250,clip.y - 70,3,-1);
                     }
                     if(this.currentFrame == 192)
                     {
                        mGF.effectMgr.slashEffect(clip.x - 350,clip.y - 70,3,-1);
                     }
                     if(this.currentFrame == 199)
                     {
                        mGF.effectMgr.slashEffect(clip.x - 450,clip.y - 70,3,-1);
                     }
                  }
                  else
                  {
                     if(this.currentFrame == 171)
                     {
                        mGF.effectMgr.slashEffect(clip.x + 25,clip.y - 70,3,1);
                     }
                     if(this.currentFrame == 178)
                     {
                        mGF.effectMgr.slashEffect(clip.x + 125,clip.y - 70,3,1);
                     }
                     if(this.currentFrame == 185)
                     {
                        mGF.effectMgr.slashEffect(clip.x + 250,clip.y - 70,3,1);
                     }
                     if(this.currentFrame == 192)
                     {
                        mGF.effectMgr.slashEffect(clip.x + 350,clip.y - 70,3,1);
                     }
                     if(this.currentFrame == 199)
                     {
                        mGF.effectMgr.slashEffect(clip.x + 450,clip.y - 70,3,1);
                     }
                  }
                  mGF.soundMgr.playSoundEffect("hit_stab3",0.7);
               }
            }
            if(this.currentFrame == 150)
            {
               mGF.soundMgr.playSoundEffect("se_swing",0.7);
            }
            if(this.currentFrame == 169 || this.currentFrame == 175 || this.currentFrame == 182 || this.currentFrame == 189 || this.currentFrame == 196)
            {
               mGF.soundMgr.playSoundEffect("hit_explode3",0.9);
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

